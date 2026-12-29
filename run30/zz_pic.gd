extends "res://scripts/checks/shell_door_walls_check.gd"

func _run() -> void:
	root.size = Vector2i(1280, 720)
	var stage := Node3D.new()
	root.add_child(stage)
	SliceDoors.rows.clear()
	var depiction := SliceWorlds.open("social-cafe") as SliceDataDepiction
	var far := MineWorldFarField.load_for(SlicePack.select().dir, depiction.far_field_key(), "3d")
	var drawn := depiction.build(stage, far, true)
	depiction.art.assign(drawn.get_children())
	var by_place := {}
	for frame in JSON.parse_string(FileAccess.get_file_as_string(RECORDED % "social-cafe")):
		var o := MineWorldObservation.new(frame)
		by_place[o.place()] = o
	var layout := SliceLayout.new()
	layout.depiction = depiction
	for place in by_place:
		var alone := SliceLayout.new()
		alone.learn(by_place[place])
		if alone.drawn_as.get(place, "") == SliceLayout.STREET:
			layout.learn(by_place[place])
	var shells := SliceShells.load_pack(SlicePack.select().dir)
	var opener := SliceShellDoors.new()
	opener.observe(layout, shells, drawn)
	for place in ["1", "3", "9"]:
		layout.learn(by_place[place])
		shells.observe(by_place[place], layout, drawn)
	var began := Time.get_ticks_usec()
	opener.observe(layout, shells, drawn)
	print("PIC rooms opened in %.1f ms, %d meshes cut" % [(Time.get_ticks_usec() - began) / 1000.0, (opener.get("cut_meshes") if opener.get("cut_meshes") != null else {}).size()])
	var env := WorldEnvironment.new()
	env.environment = Environment.new()
	env.environment.background_mode = Environment.BG_COLOR
	env.environment.background_color = Color(0.6, 0.7, 0.8)
	env.environment.ambient_light_source = Environment.AMBIENT_SOURCE_COLOR
	env.environment.ambient_light_color = Color.WHITE
	env.environment.ambient_light_energy = 0.7
	stage.add_child(env)
	var body := Human.build(1.767, Color(0.85, 0.65, 0.52), Color(0.2, 0.12, 0.08), Color(0.6, 0.3, 0.2), Color(0.2, 0.25, 0.4),
		Color(0.5, 0.15, 0.15), Color(0.3, 0.3, 0.3), Color(0.3, 0.3, 0.3), Human.Body.REFERENCE)
	stage.add_child(body)
	var cam := Camera3D.new()
	cam.fov = CameraRig.FOV
	stage.add_child(cam)
	cam.make_current()
	for shot: Array in [["room1", Vector3(-13.98866, 0.14, -9.664872), Vector3(-13.98866, 1.819338, -8.85908)],
			["room3", Vector3(24.0, 0.14, 10.0), Vector3(24.0, 1.82, 9.2)], ["room9", Vector3(1.0, 0.14, 10.0), Vector3(1.0, 1.82, 9.2)]]:
		for skewed in [0, 1]:
			body.global_position = shot[1]
			body.rotation.y = 0.0 if shot[1].z < 0.0 else PI
			cam.global_position = shot[2]
			var ahead := Vector3(0, -0.12, -1.0 if shot[1].z < 0.0 else 1.0).rotated(Vector3.UP, 0.5 * skewed)
			if skewed:
				cam.global_position = shot[1] + Vector3(0, 1.68, 0) - Vector3(ahead.x, 0, ahead.z) * 0.8
				body.rotation.y += 0.5
			cam.look_at(cam.global_position + ahead)
			for i in 4:
				await RenderingServer.frame_post_draw
			root.get_texture().get_image().save_png(OS.get_environment("PIC") + "_%s_%d.png" % [shot[0], skewed])
	body.visible = false
	# the houses from the street and from above and behind
	for shot: Array in [["1_above", Vector3(-14, 32, -8), Vector3(-14, 0, -11)], ["3_above", Vector3(26, 32, 8), Vector3(26, 0, 12)], ["9_above", Vector3(1, 32, 8), Vector3(1, 0, 11)], ["1_street", Vector3(-14, 1.7, -2.5), Vector3(-14, 2.2, -8)], ["1_door", Vector3(-16.25, 1.7, -5), Vector3(-16.25, 1.4, -9)],
			["1_behind", Vector3(-14, 14, -32), Vector3(-14, 2, -11)], ["3_street", Vector3(24, 1.7, 1.5), Vector3(24, 2.2, 8)],
			["3_behind", Vector3(26, 14, 34), Vector3(26, 2, 14)], ["9_street", Vector3(1, 1.7, 2.5), Vector3(1, 1.8, 8)],
			["9_window", Vector3(3, 1.6, 6), Vector3(3, 1.5, 9)], ["9_behind", Vector3(1, 14, 28), Vector3(1, 2, 11)]]:
		cam.global_position = shot[1]
		cam.look_at(shot[2])
		for i in 4:
			await RenderingServer.frame_post_draw
		root.get_texture().get_image().save_png(OS.get_environment("PIC") + "_%s.png" % shot[0])
	quit()
