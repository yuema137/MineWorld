## A world drawn plainly from the server's disclosure (S14 16f-b, `docs/decisions/ARC-52.md`; the
## operator's ruling Q-16f-1 (A), which amends `ARC-146`): the depiction a world gets when this client
## has no depiction of it.
##
## It draws only what every world has: the world's far field from the pack (`far_field/<key>.yaml`;
## a pack without it is refused `FAR_FIELD_MISSING` by the far-field loader) and plain ground under it. It
## draws no place and states no entry. The layout then anchors the first place the body stands in at
## the scene's origin and glues every other place at its passages (`ARC-45` point 1); `SliceShells`
## draws each from its own `place-shape` -- a floor, walls with an opening at each doorway, a box per
## solid -- styled by the pack's `places/shells.yaml`. Every wall drawn is the server's own, so this
## is not the fallback `ARC-146` declined ("looks like the world and is not it"), and the HUD says
## what it is (`hud.depiction.plain`).
##
## Nothing here names a world or a place.
class_name SlicePlainDepiction
extends SliceDepiction

## The ground stands this far below a place's floor, so a shell's floor slab never fights it.
const GROUND_BELOW := 0.02
## The plain ground's colour.
const GROUND_PAINT := Color(0.50, 0.52, 0.46)
## Segments of the plain ground's disc (the far-field view's near disc uses 128 for a larger radius).
const GROUND_SEGMENTS := 96
## Eye height of the one protected far-field viewpoint, metres (`SliceWorld`'s standing eye).
const EYE := 1.66
## The world-independent far-field shots (ON-c1 §4.5, re-review C1-A): four eye-level views from the
## origin's eye, due north, east, south and west (the camera's yaw is the bearing negated), and one from
## 40 m above the origin looking down at the ring (ART_DIRECTION: "from above as from the street"; the
## height and pitch of Lakeside's ring aerial, `ff_l6_ring_aerial`). `--slice-farfield-shots-set=plain`
## renders them for any world, depicted or not, so a setting and its source world are shot alike; this
## depiction's own `farfield_shots` stay empty.
const SHOT_SET := [
	["ff_plain_n", Vector3(0.0, EYE, 0.0), 0.0, 2.0],
	["ff_plain_e", Vector3(0.0, EYE, 0.0), -90.0, 2.0],
	["ff_plain_s", Vector3(0.0, EYE, 0.0), 180.0, 2.0],
	["ff_plain_w", Vector3(0.0, EYE, 0.0), 90.0, 2.0],
	["ff_plain_above", Vector3(0.0, 40.0, 0.0), 0.0, -27.0],
]

var _root: Node3D = null
## The plain ground's mesh, which the far-field check measures (`ground_half_extent`).
var _ground: MeshInstance3D = null


func build(root: Node3D, far_field: MineWorldFarField, _connected: bool) -> Node3D:
	var g := Node3D.new()
	g.name = "Plain"
	root.add_child(g)
	var eyes := PackedVector3Array()
	for vp in far_field_viewpoints("protected"):
		eyes.append(vp[1])
	SliceFarFieldView.build(g, far_field, eyes)
	_plain_ground(g, float(far_field.boundary()["reach_m"]))
	_root = g
	return g


## The plain ground: a disc of the far field's `reach_m`, which by the far-field contract holds every reachable
## point (`MODULE_SPEC.md` §6.1.1). It ends where the far field's foreground begins, so the foreground and its
## water are seen past it (ON-c1b; the operator's ruling on Q-OC-6: a 400 m square here hid the bay and the lake).
func _plain_ground(parent: Node3D, reach_m: float) -> void:
	var st := SurfaceTool.new()
	st.begin(Mesh.PRIMITIVE_TRIANGLES)
	st.set_normal(Vector3.UP)
	var c := Vector3(0.0, -GROUND_BELOW, 0.0)
	# the polygon circumscribes the circle of reach_m, so a point at reach_m is never past its edge
	var rim := reach_m / cos(PI / GROUND_SEGMENTS)
	for i in GROUND_SEGMENTS:
		var a0 := TAU * i / GROUND_SEGMENTS
		var a1 := TAU * (i + 1) / GROUND_SEGMENTS
		# centre, then two rim points clockwise as seen from above, so the front face is up
		for v in [c, c + Vector3(sin(a0), 0.0, -cos(a0)) * rim, c + Vector3(sin(a1), 0.0, -cos(a1)) * rim]:
			st.set_uv(Vector2(v.x, v.z))
			st.add_vertex(v)
	var mi := MeshInstance3D.new()
	mi.name = "ground"   # as `Build.ground` named the square it replaces
	mi.mesh = st.commit()
	mi.material_override = Mats.paint(GROUND_PAINT, 0.95)
	parent.add_child(mi)
	_ground = mi
	var body := StaticBody3D.new()
	body.collision_layer = Build.LAYER_WORLD
	var shape := CollisionShape3D.new()
	var box := BoxShape3D.new()
	box.size = Vector3(2.0 * reach_m, 0.4, 2.0 * reach_m)
	shape.shape = box
	body.add_child(shape)
	body.position = Vector3(0.0, -GROUND_BELOW - 0.2, 0.0)
	parent.add_child(body)


## The plain ground's half-extent in plan (x, z), metres, from its mesh's bounds; ZERO before `build`.
func ground_half_extent() -> Vector2:
	if _ground == null or _ground.mesh == null:
		return Vector2.ZERO
	var size := _ground.mesh.get_aabb().size
	return Vector2(size.x, size.z) * 0.5


func place_volumes() -> Array[Area3D]:
	var out: Array[Area3D] = []
	if _root == null:
		return out
	for c in _root.get_children():
		if c is Area3D and c.has_meta("place_id"):
			out.append(c as Area3D)
	return out


## Offline only: the scene's origin. Connected, the body is put where the world says.
func spawn() -> Dictionary:
	return {"position": Vector3(0.0, 0.1, 0.0), "yaw": 0.0}


## One protected far-field viewpoint at the origin; no shots, no perf views. The link probe walks the
## world's own passages (`SliceProbeWorld._passages_check`), so no route is named.
func viewpoints() -> Dictionary:
	return {
		"farfield": [["VP-plain-1", Vector3(0.0, EYE, 0.0), ["protected"]]],
		"farfield_shots": [],
		"perf": [],
		"perf_breakdown": [],
		"probe_route": [],
	}


func hud_note() -> Dictionary:
	return {"key": "hud.depiction.plain", "args": {"world": key}}
