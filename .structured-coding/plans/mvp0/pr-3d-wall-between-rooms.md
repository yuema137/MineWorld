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
| C1 | one wall thickness, read by all (no picture changes) | [ ] | [ ] | [ ] |
| C2 | the probe measures the neighbours' walls (red on today's layout) | [ ] | [ ] | [ ] |
| C3 | the gap, the strip, the crossing; `ARC-45` and `ARC-52` notes | [ ] | [ ] | [ ] |
| C4 | pictures, all worlds, the evidence | [ ] | [ ] | [ ] |
