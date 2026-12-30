extends SceneTree
# item 50: the café town's plain rooms from inside, from the street and from above. Args: OUTDIR
func _init() -> void: _run.call_deferred()
func _run() -> void:
	var out: String = OS.get_cmdline_user_args()[0]
	root.content_scale_mode = Window.CONTENT_SCALE_MODE_DISABLED; root.size = Vector2i(1280, 720)
	var w := RecordedWorld.draw("social-cafe", root)
	for i in 3: await physics_frame
	w.open_doors()
	for i in 3: await physics_frame
	var main := SliceMain.new(); main.far_field = MineWorldFarField.load_for(SlicePack.select().dir, "social-cafe", "3d")
	for n in w.stage.find_children("*", "WorldEnvironment", true, false): n.free()
	main._environment(); main._sun(); main._ssil()
	var lights := {}
	for c in main.get_children(): main.remove_child(c); w.stage.add_child(c); lights[c.name] = c
	var sun := SliceSun.new(); sun.setup(lights["Sun"], lights["SkyFill"], main._env, false)
	var cam := Camera3D.new(); cam.fov = 70; cam.near = 0.05; cam.far = 1500; w.stage.add_child(cam); cam.make_current()
	for hour: String in ["0800", "1900"]:
		for i in 60: sun.follow({"elevation_deg": 24.0, "azimuth_deg": 105.0} if hour == "0800" else {"elevation_deg": -9.0, "azimuth_deg": 265.0}, "day" if hour == "0800" else "night", true, 0.1)
		for place: String in w.shells.nodes:
			var r: AABB = w.shells.interior(place)
			var c := r.get_center(); var y := r.position.y
			var name: String = str(w.layout.tags.get(place, [place])).replace("\"", "").replace("[", "").replace("]", "").replace(", ", "+").left(40) + "-" + place
			var views := {"inside": [Vector3(r.position.x + 0.5, y + 1.6, r.position.z + 0.5), Vector3(r.end.x, y + 1.7, r.end.z)],
				"up": [Vector3(c.x, y + 1.5, c.z), Vector3(c.x + 1.0, y + 5.0, c.z + 0.3)]}
			for way: Array in SliceShells.ways + SliceDoors.rows:
				var sill: Vector3 = way[0]
				if r.grow(0.8).has_point(sill) and not views.has("door"):
					var n := Vector3(sin(float(way[1])), 0, cos(float(way[1])))
					views["door"] = [sill + n * 4.0 + Vector3.UP * 1.7, sill + Vector3.UP * 1.4]
			if hour == "0800": views["above"] = [c + Vector3(6, 16, 12), c]
			for v: String in views:
				cam.look_at_from_position(views[v][0], views[v][1])
				for i in 12: await process_frame
				await RenderingServer.frame_post_draw
				root.get_texture().get_image().save_jpg("%s/%s-%s-%s.jpg" % [out, name, v, hour], 0.85)
			print("PIC ", name, " ", hour)
	quit()
