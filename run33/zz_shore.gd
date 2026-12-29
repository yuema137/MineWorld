extends SceneTree
func _init() -> void:
	_run.call_deferred()
func _run() -> void:
	var stage := Node3D.new()
	root.add_child(stage)
	SliceDoors.rows.clear()
	var depiction := SliceWorlds.open("lakeside")
	var drawn := depiction.build(stage, MineWorldFarField.load_for(SlicePack.select().dir, depiction.far_field_key(), "3d"), true)
	var by_place := {}
	for frame in JSON.parse_string(FileAccess.get_file_as_string("res://../../tests/fixtures/observations/layout/lakeside.json")):
		var o := MineWorldObservation.new(frame)
		by_place[o.place()] = o
	var layout := SliceLayout.new()
	layout.depiction = depiction
	var furn := SliceFurnishings.load_pack(SlicePack.select().dir)
	for place in ["4", "1", "2", "3", "5", "6", "7"]:
		layout.learn(by_place[place])
		furn.observe(by_place[place], layout, drawn)
	var env := WorldEnvironment.new()
	env.environment = Environment.new()
	env.environment.background_mode = Environment.BG_COLOR
	env.environment.background_color = Color(0.6, 0.7, 0.8)
	env.environment.ambient_light_source = Environment.AMBIENT_SOURCE_COLOR
	env.environment.ambient_light_color = Color.WHITE
	env.environment.ambient_light_energy = 0.8
	stage.add_child(env)
	var cam := Camera3D.new()
	cam.fov = CameraRig.FOV
	stage.add_child(cam)
	cam.make_current()
	var d := depiction as SliceDataDepiction
	var shots := []
	for piece in by_place["6"].component_value("6", "place-shape")["furnishings"]:
		var at: Vector3 = layout.to_scene("6", piece["at"])
		at.y = d.ground_height(at.x, at.z)
		for side: Array in [["from_land", Vector3(2.0, 0.0, -3.0)], ["from_lake", Vector3(-2.5, 0.0, 2.5)]]:
			var eye: Vector3 = at + side[1]
			eye.y = maxf(d.ground_height(eye.x, eye.z), -1.0) + 1.5
			shots.append(["%s_%s" % [String(piece["key"]).replace(".", "_"), side[0]], eye, at + Vector3.UP * 0.4])
	shots.append(["shore_whole", Vector3(2.0, 3.0, 0.0), Vector3(-4.0, -0.5, 8.0)])
	shots.append(["yard_pump", Vector3(-10.4, 1.7, -8.4), Vector3(-12, 0.4, -10)])
	for shot: Array in shots:
		print("SHOT ", shot)
		cam.global_position = shot[1]
		cam.look_at(shot[2])
		for i in 6:
			await RenderingServer.frame_post_draw
		root.get_texture().get_image().save_png(OS.get_environment("PIC") + "_%s.png" % shot[0])
	quit()
