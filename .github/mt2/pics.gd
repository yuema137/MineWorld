extends SceneTree
# pictures of a seated body and what is round it, no light but its own
func _init() -> void: _run.call_deferred()
func _run() -> void:
	DirAccess.make_dir_recursive_absolute("/tmp/pics")
	root.size = Vector2i(1000, 700)
	var cam := Camera3D.new(); root.add_child(cam); cam.fov = 38; cam.near = 0.02
	var sun := DirectionalLight3D.new(); root.add_child(sun); sun.rotation = Vector3(-0.9, 0.6, 0)
	var env := WorldEnvironment.new(); env.environment = Environment.new(); root.add_child(env)
	env.environment.background_mode = Environment.BG_COLOR; env.environment.background_color = Color(0.8, 0.84, 0.88)
	env.environment.ambient_light_source = Environment.AMBIENT_SOURCE_COLOR; env.environment.ambient_light_color = Color.WHITE; env.environment.ambient_light_energy = 0.7
	var shots := [["social-cafe", "table-1.1", "otto-brandt"], ["social-cafe", "table-1.1", "wes-calloway"], ["lakeside", "long-table.1", "vera-lindgren"], ["lakeside", "long-table.1", "carol-mensah"], ["social-cafe", "window-stools.1", "hana-sato"]]
	var cast := SliceCast.load_pack(SlicePack.select().dir)
	for world in ["social-cafe", "lakeside"]:
		var w := RecordedWorld.draw(world, root)
		for n in w.stage.find_children("*", "WorldEnvironment", true, false): n.free()
		for n in w.stage.find_children("*", "DirectionalLight3D", true, false): n.free()
		cam.make_current()
		for i in 3: await physics_frame
		for s: Array in shots:
			if s[0] != world: continue
			for o in w.seen:
				var points: Array = w.furnishings.sit_points.get(o.place(), [])
				if not points.any(func(p: Dictionary) -> bool: return p["key"] == s[1]): continue
				var pose := SliceSeating.new(SlicePack.select().dir, world).pose_of(MineWorldSitRule.tags_of(o), points, s[1])
				var at := w.layout.to_scene(o.place(), {"x": pose["pelvis"].x, "y": pose["pelvis"].y})
				var yaw := MineWorldSpace.yaw_to_3d_radians({"yaw": pose["facing"]}) + PI
				var furniture: Node3D = w.furnishings.nodes[o.place()]
				for c in w.drawn.get_children(): c.visible = c.is_ancestor_of(furniture)
				var rng := RandomNumberGenerator.new(); rng.seed = 1
				var npc := NPC.make_body(rng, NPC.Pose.STAND, 1.72, cast.body_for(s[2])); w.stage.add_child(npc); npc.global_position = at; npc.rotation.y = yaw
				await npc.body.sit_on(pose["seat_height_m"]); await npc.body.seat_settled_pose()
				var b := Basis(Vector3.UP, yaw)
				var views := {"side": [Vector3(2.0, 0.75, 0.25), Vector3(0, 0.55, 0.25)], "back": [Vector3(-0.9, 1.3, -1.6), Vector3(0, 0.6, 0.1)], "low": [Vector3(1.0, 0.3, 1.3), Vector3(0, 0.4, 0.3)]}
				for v: String in views:
					cam.global_position = at + b * views[v][0]; cam.look_at(at + b * views[v][1])
					for i in 6: await process_frame
					await RenderingServer.frame_post_draw
					root.get_texture().get_image().save_png("/tmp/pics/%s-%s-%s-%s.png" % [world, s[1], s[2], v])
					print("PIC ", s, v)
				npc.queue_free()
				await process_frame
		w.stage.free()
	quit()
