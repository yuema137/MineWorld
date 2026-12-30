## A doorway between two places that are drawn one wall apart, seen from one of them (#1026, `ARC-45` note,
## `ARC-52` note).
##
## A doorway point lies inside its own floor, so with the two points laid on one spot the two floors overlapped and each
## room's walls stood in the other's floor. Instead the two floors stand one wall (`PlaceWall.thickness`) apart, edge
## to edge, with the doorway points opposite each other:
##
##    this floor        | wall |        the other floor
##    ...... here ......|      |...... there ......
##
## The edge is the one nearest the doorway point. The other floor is disclosed only once somebody stands in it; until
## then its edge is taken to be as far from its doorway point as this one is.
##
## Every length is in metres and in the place's own frame (x east, y north). Nothing here decides who may cross.
class_name DoorwayGap
extends RefCounted

## The place it leads to.
var to := ""
## The doorway point on this side, the edge's outward normal, and how far the point lies inside the edge.
var here := Vector2.ZERO
var out := Vector2.ZERO
var inside := 0.0
## The same for the other side.
var there := Vector2.ZERO
var far_out := Vector2.ZERO
var far_inside := 0.0
## Whether the other floor is disclosed.
var known := false


## `passage` as `SliceLayout.passages` keeps them, from the place shaped `shape` into one shaped `far` ({} while it is not
## disclosed).
static func of(shape: Dictionary, passage: Dictionary, far: Dictionary) -> DoorwayGap:
	var g := DoorwayGap.new()
	g.to = passage["to"]
	g.here = SliceShells._m(passage["here"])
	g.out = SliceShells.outward(shape, passage["here"])
	g.inside = _inside(shape, g.here, g.out)
	g.there = SliceShells._m(passage["there"])
	g.known = not far.is_empty()
	g.far_out = -g.out if far.is_empty() else SliceShells.outward(far, passage["there"])
	g.far_inside = g.inside if far.is_empty() else _inside(far, g.there, g.far_out)
	return g


## The positions, along the edge of `shape` with outward normal `edge`, of the doorway points that open in it: those
## within `SliceClientBodies.DOOR_EDGE` of it, and those farther in that have no nearer edge.
static func openings(shape: Dictionary, points: Array, edge: Vector2) -> Array:
	var at := []
	for p: Vector2 in points:
		if absf(_inside(shape, p, edge)) <= SliceClientBodies.DOOR_EDGE \
				or SliceShells.outward(shape, {"x": p.x * 1000.0, "y": p.y * 1000.0}) == edge:
			at.append(p.x if edge.x == 0.0 else p.y)
	return at


## Whether the two edges face each other. Where they do not, no wall can stand between the two floors.
func faces() -> bool:
	return far_out == -out


## Where the other frame's (0, 0) lies in this one.
func origin() -> Vector2:
	return here - there + (out * (inside + PlaceWall.thickness + far_inside) if faces() else Vector2.ZERO)


## How far `p` lies past this floor's edge; negative inside it.
func past(p: Vector2) -> float:
	return (p - here).dot(out) - inside


## Whether `p` lies beside the doorway, as wide as the invisible walls leave it open.
func beside(p: Vector2) -> bool:
	return absf((p - here).dot(_along())) <= SliceClientBodies.DOOR_GAP * 0.5


## `p`, or the nearest point to it where a body fits on this floor when `p` lies in the doorway or past it.
func on_floor(p: Vector2) -> Vector2:
	return p - out * maxf(0.0, past(p) + _room(inside)) if beside(p) else p


## The point opposite `p` where a body fits on the other floor, in the other place's frame; the doorway point while that
## floor is not disclosed, the one point that is certainly on it.
func across(p: Vector2) -> Vector2:
	if not known:
		return there
	return there + _along() * (p - here).dot(_along()) + far_out * (far_inside - _room(far_inside))


func _along() -> Vector2:
	return Vector2(absf(out.y), absf(out.x))


## How far from an edge the middle of a body stands at least; a doorway point nearer than that is itself good enough.
static func _room(depth: float) -> float:
	return minf(Player.CAPSULE_RADIUS, depth)


static func _inside(shape: Dictionary, p: Vector2, edge: Vector2) -> float:
	var floor_d: Dictionary = shape.get("floor", {})
	var corner := SliceShells._m(floor_d.get("max" if edge.x + edge.y > 0.0 else "min", {}))
	return (corner - p).dot(edge)
