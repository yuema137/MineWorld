extends SceneTree

## A clip of people walking at the world's speed × the time scale, drawn by the client's own `SliceFigures` (the evidence
## of `pr-research-parity.md` §4.6 for the progress page; windowed, not a test). Three people walk to and fro along a
## street a scripted world strides at 1.34 m per world second — a stride every 1 / scale wall seconds, observed every
## 100 ms as a server sends frames — and the frames are written with their wall time, so they assemble at real speed.
##
##   godot --path clients/3d-spike --script res://scripts/slice/walk_clip.gd -- --scale=12 --out=<dir>

const WORLD_SPEED := 1.34
const OBSERVE_EVERY_S := 0.1
const HALF_TRACK := 7.0
const LANES := [-1.2, 0.0, 1.2]

var _scale := 1
var _out := ""
var _seconds := 10.0


func _init() -> void:
	for argument in OS.get_cmdline_user_args():
		var pair := argument.trim_prefix("--").split("=", true, 1)
		if pair.size() != 2:
			continue
		match pair[0]:
			"scale":
				_scale = int(pair[1])
			"out":
				_out = pair[1]
			"seconds":
				_seconds = float(pair[1])
	await process_frame
	await _run()
	await SliceQuit.when_drained(self, 0)


func _run() -> void:
	DirAccess.make_dir_recursive_absolute(_out)
	var holder := Node3D.new()
	root.add_child(holder)
	_stage(holder)
	var figures := SliceFigures.new()
	figures.world_root = holder
	figures.time_scale = _scale
	holder.add_child(figures)
	var drawn := WORLD_SPEED * _scale
	var at: Array = []
	var toward: Array = []
	for i in LANES.size():
		at.append(Vector3(-HALF_TRACK + 4.0 * i, 0, LANES[i]))
		toward.append(1.0 if i % 2 == 0 else -1.0)
	figures.observe(_seen(at, drawn))
	var stride_s := 1.0 / _scale
	var started := Time.get_ticks_usec()
	var next_stride := stride_s
	var next_observe := 0.0
	var frames := 0
	while true:
		await process_frame
		var t := float(Time.get_ticks_usec() - started) / 1e6
		if t > _seconds:
			break
		while t >= next_stride:
			for i in at.size():
				var x: float = at[i].x + WORLD_SPEED * toward[i]
				if absf(x) > HALF_TRACK:
					toward[i] = -toward[i]
					x = at[i].x + WORLD_SPEED * toward[i]
				at[i] = Vector3(x, 0, at[i].z)
			next_stride += stride_s
		if t >= next_observe:
			figures.observe(_seen(at, drawn))
			next_observe += OBSERVE_EVERY_S
		await RenderingServer.frame_post_draw
		var image := root.get_texture().get_image()
		image.resize(image.get_width() / 2, image.get_height() / 2)
		image.save_png("%s/f_%06d.png" % [_out, int(t * 1000.0)])
		frames += 1
	print("CLIP %s scale %d frames %d" % [_out, _scale, frames])


func _seen(at: Array, drawn: float) -> Dictionary:
	var seen := {}
	for i in at.size():
		seen[str(7 + i)] = {"at": at[i], "yaw": PI * 0.5, "label": "Walker %d" % (i + 1), "drawn_speed": drawn}
	return seen


## A street-grey floor, a sun, a sky colour and a camera across the street.
func _stage(holder: Node3D) -> void:
	var ground := MeshInstance3D.new()
	var plane := PlaneMesh.new()
	plane.size = Vector2(60, 20)
	ground.mesh = plane
	var material := StandardMaterial3D.new()
	material.albedo_color = Color(0.55, 0.55, 0.52)
	ground.material_override = material
	holder.add_child(ground)
	var sun := DirectionalLight3D.new()
	sun.rotation_degrees = Vector3(-50, 30, 0)
	sun.shadow_enabled = true
	holder.add_child(sun)
	var environment := WorldEnvironment.new()
	var env := Environment.new()
	env.background_mode = Environment.BG_COLOR
	env.background_color = Color(0.62, 0.74, 0.86)
	env.ambient_light_source = Environment.AMBIENT_SOURCE_COLOR
	env.ambient_light_color = Color(0.7, 0.7, 0.75)
	environment.environment = env
	holder.add_child(environment)
	var camera := Camera3D.new()
	camera.position = Vector3(0, 2.2, 11)
	camera.rotation_degrees = Vector3(-6, 0, 0)
	camera.fov = 60
	holder.add_child(camera)
	camera.make_current()
	var label := Label3D.new()
	label.text = "%d×" % _scale
	label.position = Vector3(0, 3.6, 0)
	label.font_size = 64
	holder.add_child(label)
