## Every body the client draws, sitting down, seated and getting up, written out for the bake of the seated arms
## (`cast.py seated-arms`, `mwcast/seated_arms.py`; #1159). Per body `<id>.json` (the surfaces, the bone each skin slot
## follows, the seat set taken, whether the seat is `cut`) and `<id>.bin`: each surface's vertices, slots, weights and
## faces, then each moment's bone poses in the body node's own frame, every modifier applied. Python skins them.
##
##     godot --headless --path clients/3d-spike --fixed-fps 30 -s tools/seated_dump.gd -- \
##         --bodies <json> --out <dir> --seat <height m>
##
## `--bodies` is `mwcast/ground.py bodies()`'s listing. It measures nothing and decides nothing.
extends SceneTree

## Every third frame of the fixed 30 a second: ten moments a second.
const EVERY := 3
## Moments of the seated loop, evenly spread over it.
const SEATED_MOMENTS := 5

var _args := {}
var _poses: Array[Transform3D] = []


func _initialize() -> void:
	var raw := OS.get_cmdline_user_args()
	for i in range(0, raw.size() - 1, 2):
		_args[raw[i].trim_prefix("--")] = raw[i + 1]
	_run.call_deferred()


func _run() -> void:
	var out: String = _args["out"]
	var seat := float(_args["seat"])
	DirAccess.make_dir_recursive_absolute(out)
	var stage := Node3D.new()
	root.add_child(stage)
	_floor(stage)
	for entry: Dictionary in JSON.parse_string(FileAccess.get_file_as_string(String(_args["bodies"]))):
		var n := _build(entry)
		stage.add_child(n)
		n.body.skeleton.skeleton_updated.connect(_read_poses.bind(n))
		await _write(n, String(entry["id"]), out, seat)
		n.queue_free()
		await process_frame
	print("seated_dump: done")
	await SliceQuit.when_drained(self, 0)


## A person built as the client draws one (`NPC`), standing on the stage's origin and facing +z.
func _build(entry: Dictionary) -> NPC:
	var rng := RandomNumberGenerator.new()
	rng.seed = hash(String(entry["id"]))
	if entry.get("reference", false):
		return NPC.make(rng, NPC.Pose.STAND, Human.CANONICAL_HEIGHT, true)
	var m: Variant = JSON.parse_string(FileAccess.get_file_as_string(String(entry["manifest"])))
	return NPC.make_body(rng, NPC.Pose.STAND, 0.0, {"kind": "cast", "manifest": m})


func _floor(stage: Node3D) -> void:
	var body := StaticBody3D.new()
	body.collision_layer = Build.LAYER_WORLD
	var shape := CollisionShape3D.new()
	var box := BoxShape3D.new()
	box.size = Vector3(20.0, 1.0, 20.0)
	shape.shape = box
	shape.position.y = -0.5
	body.add_child(shape)
	stage.add_child(body)


func _read_poses(n: NPC) -> void:
	var sk := n.body.skeleton
	var to := n.global_transform.affine_inverse() * sk.global_transform
	_poses.clear()
	for i in sk.get_bone_count():
		_poses.append(to * sk.get_bone_global_pose(i))


func _write(n: NPC, id: String, out: String, seat: float) -> void:
	var h := n.body
	var f := FileAccess.open(out.path_join(id + ".bin"), FileAccess.WRITE)
	var doc := {"id": id, "seat_m": seat, "fps": 30.0 / EVERY, "scale": h.skeleton.global_transform.basis.get_scale().x,
		"bones": Array(range(h.skeleton.get_bone_count())).map(func(i: int) -> String: return h.skeleton.get_bone_name(i)),
		"surfaces": _surfaces(h.skeleton, id, f), "moments": []}
	await h.premeasure([seat])
	n.global_transform = Transform3D.IDENTITY
	for i in 20:
		await process_frame
	doc["cut"] = h.seat_cut(seat)
	await h.sit_on(seat, not doc["cut"], seat)
	await _moments(h, "down", doc, f)
	var loop := roundi((Human._sit_clips(h.seat_set())["SitIdle"] as Animation).length * 30.0)
	if doc["cut"]:
		for i in 20:
			await process_frame   # out of the cross-fade into the seated loop
	for i in loop:
		await process_frame
		if i % maxi(1, loop / SEATED_MOMENTS) == 0:
			_moment("idle", i / 30.0, doc, f)
	doc["set"] = h.seat_set()
	if not doc["cut"]:
		h.stand(true, seat)
		await _moments(h, "up", doc, f)
	f.close()
	var j := FileAccess.open(out.path_join(id + ".json"), FileAccess.WRITE)
	j.store_string(JSON.stringify(doc))
	j.close()
	print("seated_dump: %s: %s, %d moments%s" % [id, doc["set"], doc["moments"].size(), ", cut" if doc["cut"] else ""])


## Every moment of the clip `phase` while the body plays it, at the clip's own time.
func _moments(h: Human, phase: String, doc: Dictionary, f: FileAccess) -> void:
	var k := 0
	while h.seat._seat_phase == phase:
		await process_frame
		var now := h.seat.clip_now()
		if h.seat._seat_phase == phase and now.get("phase", "") == phase:
			if k % EVERY == 0:
				_moment(phase, float(now["at"]), doc, f)
			k += 1


func _moment(phase: String, at: float, doc: Dictionary, f: FileAccess) -> void:
	doc["moments"].append({"phase": phase, "at": at})
	var row := PackedFloat32Array()
	for t in _poses:
		for c: Vector3 in [t.basis.x, t.basis.y, t.basis.z, t.origin]:
			row.append_array(PackedFloat32Array([c.x, c.y, c.z]))
	f.store_buffer(row.to_byte_array())


## The skinned surfaces: their sizes and, per skin slot, the bone and the bind pose; the arrays go into `f`.
func _surfaces(sk: Skeleton3D, id: String, f: FileAccess) -> Array:
	var out := []
	for mi: MeshInstance3D in sk.find_children("*", "MeshInstance3D", true, false):
		if mi.skin == null:
			continue
		var slots := []
		for b in mi.skin.get_bind_count():
			var bone := mi.skin.get_bind_bone(b)
			var t := mi.skin.get_bind_pose(b)
			slots.append({"bone": bone if bone >= 0 else sk.find_bone(mi.skin.get_bind_name(b)),
				"bind": [t.basis.x, t.basis.y, t.basis.z, t.origin].map(func(c: Vector3) -> Array: return [c.x, c.y, c.z])})
		for s in mi.mesh.get_surface_count():
			var got := SkinArrays.read(mi.mesh, s, mi.skin.get_bind_count(), id)
			if got.is_empty() or got.has("unreadable"):
				printerr("seated_dump: %s: a surface cannot be read" % id)
				continue
			var faces: PackedInt32Array = mi.mesh.surface_get_arrays(s)[Mesh.ARRAY_INDEX]
			var v: PackedVector3Array = got["v"]
			f.store_buffer(v.to_byte_array())
			f.store_buffer((got["bi"] as PackedInt32Array).to_byte_array())
			f.store_buffer((got["bw"] as PackedFloat32Array).to_byte_array())
			f.store_buffer(faces.to_byte_array())
			out.append({"vertices": v.size(), "per": int(got["per"]), "indices": faces.size(), "slots": slots})
	return out
