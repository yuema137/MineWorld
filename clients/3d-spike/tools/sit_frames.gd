extends SceneTree
## Stills of a body sitting down, sitting and getting up with the recorded clips (PR S34-f C2's review frames):
## a seat box `height` high, the body's node at the pelvis point and the sit point `depth` in front of it, as
## `SliceFigures` will place them. Prints the seated contact (the body's lowest seat vertex against the seat) and
## the lowest foot at every captured frame; saves one PNG per frame and a strip.
##   godot --path clients/3d-spike --resolution 900x900 --script res://tools/sit_frames.gd -- <out dir> <height> <depth> [--old]
## `--old` draws the seat as `main` did before S34-f: placed at once in the seated loop, no transition.
var out := "user://sit_frames"
var height := 0.45
var depth := 0.45
var old := false
var cam: Camera3D
var h: Human


func _initialize() -> void:
	var a := OS.get_cmdline_user_args()
	if a.size() > 0:
		out = a[0]
	if a.size() > 1:
		height = float(a[1])
	if a.size() > 2:
		depth = float(a[2])
	old = "--old" in a
	DirAccess.make_dir_recursive_absolute(out)
	var env := Environment.new()
	env.background_mode = Environment.BG_COLOR
	env.background_color = Color(0.80, 0.82, 0.85)
	env.ambient_light_source = Environment.AMBIENT_SOURCE_COLOR
	env.ambient_light_color = Color(0.75, 0.75, 0.78)
	env.ambient_light_energy = 0.6
	env.tonemap_mode = Environment.TONE_MAPPER_AGX
	var we := WorldEnvironment.new()
	we.environment = env
	root.add_child(we)
	var sun := DirectionalLight3D.new()
	sun.light_energy = 2.0
	sun.shadow_enabled = true
	sun.rotation_degrees = Vector3(-40.0, 140.0, 0.0)
	root.add_child(sun)
	var floor_mi := MeshInstance3D.new()
	var pm := PlaneMesh.new()
	pm.size = Vector2(6, 6)
	floor_mi.mesh = pm
	var fm := StandardMaterial3D.new()
	fm.albedo_color = Color(0.55, 0.52, 0.48)
	floor_mi.material_override = fm
	root.add_child(floor_mi)
	# the seat: a box whose top is `height`, behind the pelvis point (the node), as a bench or a stool is
	var seat := MeshInstance3D.new()
	var bm := BoxMesh.new()
	bm.size = Vector3(0.5, height, 0.42)
	seat.mesh = bm
	seat.position = Vector3(0.0, height * 0.5, -0.06)
	var sm := StandardMaterial3D.new()
	sm.albedo_color = Color(0.45, 0.30, 0.18)
	seat.material_override = sm
	root.add_child(seat)
	h = Human.build(1.72, NPC.REF_SKIN, NPC.REF_HAIR, NPC.REF_TEE, NPC.REF_JEANS, NPC.REF_SHOE)
	root.add_child(h)
	cam = Camera3D.new()
	cam.fov = 40.0
	root.add_child(cam)
	_run.call_deferred()


func _run() -> void:
	cam.look_at_from_position(Vector3(2.2, 1.0, 0.35), Vector3(0.0, 0.72, 0.25))
	# after getting up the body stands where the take's path left it: the node goes there, as `SliceFigures` does
	h.seat_settled.connect(func(phase: String, offset: Vector3) -> void:
		if phase == "up":
			h.global_position += offset)
	for i in 6:
		await process_frame
	var frames: Array[Image] = []
	var t0 := Time.get_ticks_msec()
	if old:
		await h.sit_on(height, false)
		for i in 4:
			await process_frame
		frames.append(await _shot("seated, placed at once (before S34-f)"))
	else:
		var over: float = await h.sit_on(height, true, depth)
		print("SIT over %.3f set %s" % [over, h.seat._seat_set])
		var times := [0.0, 0.6, 1.2, 1.8, 2.6, 3.4]
		for i in times.size():
			while (Time.get_ticks_msec() - t0) / 1000.0 < times[i]:
				await process_frame
			frames.append(await _shot("sit %.1f s" % times[i]))
		h.stand(true, depth)
		var t1 := Time.get_ticks_msec()
		for s in [0.5, 1.0, 1.6, 2.4]:
			while (Time.get_ticks_msec() - t1) / 1000.0 < s:
				await process_frame
			frames.append(await _shot("stand %.1f s" % s))
	var strip := Image.create(frames[0].get_width() * frames.size(), frames[0].get_height(), false, frames[0].get_format())
	for i in frames.size():
		strip.blit_rect(frames[i], Rect2i(Vector2i.ZERO, frames[i].get_size()), Vector2i(frames[i].get_width() * i, 0))
	strip.save_png(out.path_join("strip.png"))
	print("SIT_FRAMES wrote %s (%d frames)" % [out.path_join("strip.png"), frames.size()])
	await SliceQuit.when_drained(self, 0)


func _shot(label: String) -> Image:
	await RenderingServer.frame_post_draw
	var img := root.get_viewport().get_texture().get_image()
	img.resize(360, 360)
	var low := SeatContact.lowest(h)
	var feet := minf(h.foot_position(true).y, h.foot_position(false).y)
	var pb := h._tree.get("parameters/playback") as AnimationNodeStateMachinePlayback
	print("FRAME %s: phase %s, state %s at %.2f s, seat vertex %+.3f m vs seat %.3f, lowest foot %+.3f m" % [label,
		h.seat._seat_phase, pb.get_current_node(), pb.get_current_play_position(), low, height, feet])
	return img
