# PR: one wall stands between two plainly drawn rooms (#1026)

## DESIGN FROZEN (operator approved 2026-12-29, item 32)

The operator's words, about every item of the progress page: "全部同意", and "方向基本都同意，但是要注意generic 不要hardcode".
Approved as recommended: the neighbouring room moves outward by one wall thickness, in the simply drawn rooms of the 3D client only;
world data and saves stay as they are.
**Earlier rulings this changes:** [`ARC-45`](../../../docs/decisions/ARC-45.md) point 1 (a place is glued with its doorway point on the
other one's) for 3D shells, and [`ARC-52`](../../../docs/decisions/ARC-52.md) point 3 with its accepted limitation that walls stand
inside the neighbour's floor. The 2D client keeps `ARC-45` point 1.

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
- **One wall.** The strip between the edges holds the wall of both rooms. Each draws it from its own edge outward, and the outer face
  stops 1 mm short, so the two faces never lie in one plane. Seen from either room it is that room's wall in that room's colour.

### 2.1 The neighbour's floor is known only once somebody stands in it

The server discloses the shape of the place the observer is in. Before that the client knows the passage with its two points.

1. **Bound, not yet entered.** Nothing is drawn but the threshold. It begins one wall beyond this floor's edge, which is known. For the
   other side the client assumes the same distance from doorway point to edge as on this side.
2. **First entered.** Its shape arrives. Its origin is set by the rule of §2, before anything of it is drawn and before any further
   place is bound from it. The player's body moves with it. Where both distances are equal, as in every bundled world, nothing moves.
3. **Afterwards** the origin never changes, also when the place is reached through another doorway.

### 2.2 The strip between the floors

- **Ground.** The floor is drawn through the doorway's opening, one wall deep, in the style of the place that is drawn first. Not
  twice.
- **Which place the body is in.** The one it came from, until it is past the other floor's edge (`SliceShells.keep` today). The position
  reported from within the strip is the nearest point of that place's floor, so nobody is reported outside a floor.
- **The server decides the crossing**, as before. It places a person at the doorway point; the drawn body walks there.
- **Ceiling and brick** (#1152, #1147) use the moved room. The strip above the opening belongs to the lintel, and the ceiling ends at
  the floor's edge.

## 3. One thickness

`WALL_THICKNESS` in `slice/client_bodies.gd` and `WALL_T` in `depictions/box_depiction.gd` are the same 0.20 m written twice. They become
**one named value** in one file, `scripts/places/wall.gd`: 0.20 m, with its reason beside it: the thickness of the invisible perimeter that
the `bodies` pack uses (step-11 SD-B11). The invisible wall, the drawn wall, the door's opening, the drawn houses and the gap of §2 all
read it. A test may set another one.

The place's data has no wall thickness, and the client has no file for such values. A thickness for each kind of room in the
presentation pack would be a new field of a public format that no world asks for; it is filed as #1232 and is not built here.

`interior.gd` has walls of its own, 0.30 m, for hand-drawn rooms. They are drawn inside their own room and stay.

## 4. Acceptance

| Id | Criterion |
| --- | --- |
| AC-WR-1 | No wall drawn by one plain place stands in the open floor of another: 0 in Social Café, Market Town and `bodies-yard`; 6 or fewer in Lakeside, each named with its cause (several rooms there share one edge in the data) |
| AC-WR-2 | The geometry probe measures the drawn walls of the neighbours too, and no wall drawn in a place's open ground is more than 150 mm from a disclosed one, those of Lakeside in AC-WR-1 excepted by name |
| AC-WR-3 | A made-up world whose doorway points lie 0.25 m and 0.9 m from their edges, with a thickness of 0.35 m: the floors are 0.35 m apart and the doorways in line |
| AC-WR-4 | Walking through each doorway in both directions, the body never falls, never stops in the strip and is never reported outside a floor; one crossing each way |
| AC-WR-5 | A place reached by two doorways keeps the origin it had when it was first drawn |
| AC-WR-6 | Pictures before and after of a person beside the wall, in the café drawn without art and in `bodies-yard` |
| AC-WR-7 | `shell_door_walls_check`, the ceiling's check and the brick's check pass with the moved rooms |
| AC-WR-8 | The 2D client's layout and every record and baseline are unchanged |

Planted mistakes that must fail: the thickness left out of the gap (1, 3); 0.4 m assumed on the far side after its shape is known (3);
the origin set again at a second doorway (5); no ground in the strip (4); the strip counted to the next place (4); 0.20 written into the gap (3).

**Not measured before the build:** how it looks in `commute-town`; whether the 1 mm is enough at a distance (a picture from 30 m decides).

## 5. Generic: the condition of the approval, point by point

| | |
| --- | --- |
| 1. Names | none. The rule speaks of two floors and a doorway |
| 2. Numbers | the thickness, one value with its source. The 1 mm is a drawing fact: two faces in one plane flicker |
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
