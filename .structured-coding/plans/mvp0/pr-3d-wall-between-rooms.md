# PR: one wall stands between two plainly drawn rooms (#1026)

## DESIGN FROZEN (operator approved 2026-12-29, item 32)

The operator's words, about every item of the progress page: "全部同意", and "方向基本都同意，但是要注意generic 不要hardcode".
Approved as recommended: the neighbouring room moves outward by one wall thickness, in the simply drawn rooms of the 3D client only;
world data and saves stay as they are.
**Earlier rulings this changes:** [`ARC-45`](../../../docs/decisions/ARC-45.md) point 1 (a place is glued with its doorway point on the
other one's) for 3D shells, and [`ARC-52`](../../../docs/decisions/ARC-52.md) point 3 with its accepted limitation that walls stand
inside the neighbour's floor. In [`pr-3d-room-ceilings.md`](pr-3d-room-ceilings.md) C-1 (the ceiling lies over the walls' thickness) the
ceiling lies over the wall as it is drawn, which is half as thick between two rooms (§2). The 2D client keeps `ARC-45` point 1.

**Issue:** #1026; the same fault in `bodies-yard` from #1149. **Owner:** the 3D client, `clients/3d-spike/scripts/places/` and
`slice/slice_layout.gd`. **Audit base:** `origin/main` at `a3cf69248`.
**Starts:** when #1147 (the house's brick cut at the rooms) and #1152 (ceilings) are on main. Both take a room's position; this moves it.
**Lands:** any time after. No save, no wire, no pack format and no world file changes.

---

## 1. The cause

Two places are glued with their doorway points on one spot. A doorway point lies inside its own floor (0.4 m in the bundled worlds,
an authoring habit and not a rule), so two floors overlap by both distances, 0.8 m. Each place's walls are drawn 0.2 m outside its own
floor, so they stand in the open floor of the other. Somebody beside such a wall is swallowed by it.

Counted on main: 10 such walls in Social Café, 10 in Market Town, 2 in `bodies-yard`, 21 in Lakeside. `commute-town` was not measured.

## 2. The rule

**Two floors joined by a doorway are drawn one wall thickness apart, measured between their edges.** The doorway points stay opposite
each other along the wall. The distance follows from the two disclosed floors; no doorway distance is assumed.

```text
 floor of A        | wall |        floor of B
 ........ here ....|      |.... there ........
                 edge A   edge B = edge A + thickness, along A's outward normal at `here`
```

- **Edge.** The floor edge nearest the doorway point (`SliceShells.outward`, as the threshold uses it today).
- **Applies** where a place is bound as a SHELL glued at its passage. A place behind a drawn door keeps its place on the door's
  in-point: that door has its own depth. Drawn rooms and streets do not move.
- **Does not apply** where the two edges do not face each other (both doorways in walls of the same side). Then the points are glued as
  today, and the layout report names the pair.
- **One wall, two halves.** On an edge where the place across the doorway is a shell that draws walls too, each room draws its wall half as
  thick, from its own edge to the middle of the strip. The halves meet and nowhere overlap, so no two faces lie in one plane, neither the
  long ones nor the sides of the opening, the lintel's underside or the tops. Seen from either room it is that room's wall in that
  room's colour. Where the other place draws no walls (a street), the room draws the whole thickness.
- The invisible walls keep their full thickness on every edge.

### 2.1 The neighbour's floor is known only once somebody stands in it

The server discloses the shape of the place the observer is in. Before that the client knows the passage with its two points.

1. **Bound, not yet entered.** Nothing is drawn but the threshold. It begins one wall beyond this floor's edge, which is known. For the
   other side the client assumes the same distance from doorway point to edge as on this side.
2. **First entered.** Its shape arrives. Its origin is set by the rule of §2, before anything of it is drawn and before any further
   place is bound from it. The player's body moves with it. Where both distances are equal, as in every bundled world, nothing moves.
3. **Afterwards** the origin never changes, also when the place is reached through another doorway. A place reached both through a
   drawn house door and through a plain doorway, or round a ring of rooms, may then lie out of line at the second one by a wall
   or more. The layout report names each such doorway with its distance.

### 2.2 The strip between the floors

- **The crossing is asked for at the near edge**, as today (`slice/doorway_hold.gd`, `ARC-394`, #857). The step that leaves this floor
  sends the crossing with the point of the far edge that lies opposite as the position in the next place; the server takes it within its
  distance of the doorway. The body is taken back and waits on this floor.
- **After the yes** the body walks through the strip from the near edge to the far one. While it is there it belongs to the place it has
  entered, and its position is reported as that point of the far edge. **After a no** it has never left its floor, so it stands
  in no wall's opening.
- **Turning round in the strip** asks for the crossing back at the far edge in the same way, from the other side.
- **Ground.** The floor is drawn through the doorway's opening, one wall deep, in the style of the place that is drawn first. Not
  twice.
- **Ceiling** (#1152). It lies over the room and over the wall as drawn: the room's own half between two rooms, the whole wall
  elsewhere. So the strip is covered once and is nowhere open to the sky.
- **Brick** (#1147) is cut at the moved room.

## 3. One thickness

`WALL_THICKNESS` in `slice/client_bodies.gd` and `WALL_T` in `depictions/box_depiction.gd` are the same 0.20 m written twice. They become
**one named value** in one file, `scripts/places/wall.gd`: 0.20 m, with its reason beside it: the thickness of the invisible perimeter that
the `bodies` pack uses (step-11 SD-B11). The invisible wall, the drawn wall, the door's opening, the drawn houses and the gap of §2 all
read it. A test may set another one.

Why one value and not one for each kind of room: the place's data has no wall thickness; the perimeter of `bodies` and the drawn
houses' plans use the same 0.20 m; and two rooms with different values would have to share one gap. The pack's `places/shells.yaml`
already describes the wall's look, so a thickness could live there. That is a new field of a public format that no world asks for,
filed as #1232 and not built here.

`interior.gd` has walls of its own, 0.30 m, for hand-drawn rooms. They are drawn inside their own room and stay.

## 4. Acceptance

| Id | Criterion |
| --- | --- |
| AC-WR-1 | No wall drawn by one plain place stands in the open floor of another: 0 in Social Café, Market Town and `bodies-yard`; 6 or fewer in Lakeside, each named with its cause (several rooms there share one edge in the data) |
| AC-WR-2 | The geometry probe measures the drawn walls of the neighbours too, and no wall drawn in a place's open ground is more than 150 mm from a disclosed one, those of Lakeside in AC-WR-1 excepted by name |
| AC-WR-3 | A made-up world whose doorway points lie 0.25 m and 0.9 m from their edges, with a thickness of 0.35 m: the floors are 0.35 m apart and the doorways in line |
| AC-WR-4 | Walking through each doorway in both directions, the body never falls, never stops in the strip and is never reported outside a floor; one crossing each way. At a refused doorway, in both directions, the body stays on its own floor |
| AC-WR-5 | A place reached by two doorways keeps the origin it had when it was first drawn, and the report names the second doorway with its distance |
| AC-WR-6 | Pictures before and after of a person beside the wall, in the café drawn without art and in `bodies-yard` |
| AC-WR-7 | `shell_door_walls_check`, the ceiling's check and the brick's check pass with the moved rooms |
| AC-WR-8 | The 2D client's layout and every record and baseline are unchanged |
| AC-WR-9 | No face of one drawn room lies in one plane with a face of another where the two overlap: walls, sides and top of the opening, wall tops, ceilings |

Planted mistakes that must fail: the thickness left out of the gap (1, 3); 0.4 m assumed on the far side after its shape is known (3);
the origin set again at a second doorway (5); no ground in the strip (4); the crossing asked for at the far edge only (4, refused door); both rooms draw the whole thickness (9); 0.20 written into the gap (3).

**Not measured before the build:** how it looks in `commute-town`.

## 5. Generic: the condition of the approval, point by point

| | |
| --- | --- |
| 1. Names | none. The rule speaks of two floors and a doorway |
| 2. Numbers | the thickness, one value with its source |
| 3. Kinds | every place drawn from its disclosure, in every world |
| 4. Data | none added |
| 5. Proof | AC-WR-3, a world that is none of the bundled ones, with other doorway distances and another thickness |
| 6. No abstraction | no thickness for each kind of room until a world asks for it |
| 7. Changed by the condition | nothing in what was approved. The place's data has no wall thickness, so it stays one value |

## 6. Commits

| Id | Commit | Implementation | Validation | Review |
| --- | --- | --- | --- | --- |
| C1 | one wall thickness, read by all (no picture changes) | [x] `8627888f0`, `f6684afcd` | [ ] | [ ] |
| C2 | the probe measures the neighbours' walls (red on today's layout) | [x] `f71257040` | [ ] hosted run | [ ] |
| C3 | the gap, the strip, the crossing; `ARC-45` and `ARC-52` notes | [x] | [ ] `wall_between_rooms_check` PASS on macOS; planted mistakes and the server run are hosted | [ ] |
| C4 | pictures, all worlds, the evidence | [x] pictures (in the pull request) | [ ] the bundled worlds walked on a server: hosted | [ ] |

## 7. Ledger

**What the build found, and how it differs from the text above.** The rule of §2 is unchanged.

1. *Where a body in the strip is reported* (§2.2 says: the point of the far edge that lies opposite). The server lets nobody stand nearer to an edge than a body's radius (`bodies`, `Room::admits`) and moves whoever is put there by 250 mm, which the correction rule (`ARC-50`, 150 mm) then draws as a jerk. So the point reported is the opposite one a radius inside the far floor, and the same on the near side of a doorway. While the far floor is not disclosed, the doorway point itself is reported: the only point known to lie on it.
2. *The body does not move when the neighbour's origin is set* (§2.1, point 2, says it does). The far edge is one wall beyond this edge before and after, so a body in the strip already stands right in relation to it; only the frame behind it is set. Where the edges turn out not to face each other the body is put where the world has it.
3. *Which doorway sets the origin* (§2.1 leaves it open): the one the body came through, not another that had told of the place before. So nobody ever walks into a new place through a doorway out of line.
4. *Rooms beside each other without a doorway* can also lie one wall apart (Lakeside's platform and ticket office). Both drew the whole wall in one plane. The halves are now asked of every room drawn, not only of those joined by a doorway (AC-WR-9).
5. *Two places that both draw no walls* get the ground between them along the whole edge; a strip of doorway width left the ground open beside it.
6. *A doorway point deeper than 0.5 m* (AC-WR-3 has one at 0.9 m) opened no wall at all, neither the invisible nor the drawn one. It now opens in its nearest wall. The bundled worlds have all their points at 0.4 m.
7. *Turned round in the strip and refused* the body is put on the floor it belongs to.
8. *`commute-town`* discloses no floors, so nothing there changes.
9. The ceilings of #1150 are a design on main, not code; the ceiling's part of AC-WR-7 falls to that build, which reads `SliceShells.depths`.

**Measured on macOS, 2026-12-30** (`wall_between_rooms_check`, from the recorded places, every world with its art and without):

| World, drawn without its art | Places drawn plainly | Doorways with a wall between | Pairs of rooms where a wall of one stands in the other's floor |
| --- | --- | --- | --- |
| Social Café | 9 | 16, all in line | 0 (was 8) |
| Market Town | 9 | 16, all in line | 0 (was 8) |
| `bodies-yard` | 2 | 2, all in line | 0 (was 1) |
| Lakeside | 10 | 18, all in line | 3 (was 14): cottages, boathouse, bakery and square, whose floors the data lays edge to edge |
| `commute-town` | 0 (it discloses no floors) | 0 | 0 |

*Correction (review of #1282, N1).* §1 counted "walls": 10, 10, 2 and 21. The table counts pairs of rooms, with one script on the old and the new client. The check counts each direction for itself
(a wall of A in B, a wall of B in A): 12, 12, 2 and 28 before, 0, 0, 0 and 6 now. Why §1 found fewer is not known.

With their art, Social Café and Market Town draw three plain rooms behind house doors and none joined by a plain doorway: nothing changes there.
Passed too: `same_places_check`, `shell_door_walls_check`, `doorway_hold_check`. Planted so far and caught: the thickness left out of the gap; 0.4 m
assumed on the far side. The other twelve run hosted.

**After the review of #1282.** The check did not see a wall across the way (difference 6 undone stayed PASS) and had no case in which the yes comes long before the new place is seen. Both are in now: a line
through every doorway, 1 m up, against what is drawn and against the invisible walls; and a yes half a second ahead of the first look, in which the body waits at the end of the strip. Three more mistakes to
plant: the body walks on; the invisible wall closes the doorway; the ground between is laid again and again (the reviewer's).

**It lands after #1263** (ceilings). Git will not show these at the join, and each needs a check that goes red: #1263 reads `SliceClientBodies.WALL_THICKNESS`, which is gone; its ceilings reach a whole wall out,
so two would lie in one plane over a shared wall; its doorway rows put the sill a whole wall out.
