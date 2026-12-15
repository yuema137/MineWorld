extends Node

## Stills from the running client, behind `--capture` (needs a window: `frame_post_draw` never
## arrives headless, the spike's finding). Written to `--shots=<dir>`, else `clients/2d/shots/<set>/`.
## The camera is moved for a framing and then handed back to the player.

var app: Node


func _dir() -> String:
	var dir := String(app.options.get("shots", ""))
	if dir == "":
		var set_name: String = "plain" if app.presentation.is_plain() else app.presentation.variant
		dir = ProjectSettings.globalize_path("res://shots/%s" % set_name)
	DirAccess.make_dir_recursive_absolute(dir)
	return dir


## One still at the current framing.
func shoot(name: String, zoom := 0.0, focus: Variant = null) -> void:
	var camera: Camera2D = app.camera
	var keep_zoom := camera.zoom
	camera.position_smoothing_enabled = false
	app.set_process(false)
	if zoom > 0.0:
		camera.zoom = Vector2.ONE * zoom
	if focus != null:
		camera.position = app.projection.to_screen(focus)
	for i in range(6):
		await get_tree().process_frame
	await RenderingServer.frame_post_draw
	var image := get_viewport().get_texture().get_image()
	var path := _dir().path_join(name + ".png")
	var saved := image.save_png(path)
	print("EVIDENCE ", JSON.stringify({"still": path, "saved": saved == OK, "size": [image.get_width(), image.get_height()]}))
	camera.zoom = keep_zoom
	camera.position_smoothing_enabled = true
	app.set_process(true)


## The café sequence: the room from inside, and a framing at the reference plate's scale.
func shoot_interior() -> void:
	var body: Vector2 = app.walker.body_plan
	await shoot("03_cafe_interior", 1.6, body + Vector2(1.5, -2.0))
	await shoot("04_ref_framing", 2.3, body + Vector2(0.5, -1.0))


## A clip: one frame every `1 / fps` wall seconds for `seconds`, at the current framing (the camera follows the player
## as in play), written as `<name>/f_<ms>.png` with `ms` the wall milliseconds since the clip began, so the frames can
## be assembled at their real spacing (`pr-research-parity.md` §4.6: the walk at scale 1 and 12, for the progress page).
func record(name: String, seconds: float, fps := 10.0) -> void:
	var dir := _dir().path_join(name)
	DirAccess.make_dir_recursive_absolute(dir)
	var started := Time.get_ticks_msec()
	var frames := 0
	while Time.get_ticks_msec() - started < int(seconds * 1000.0):
		await get_tree().create_timer(1.0 / fps).timeout
		await RenderingServer.frame_post_draw
		var image := get_viewport().get_texture().get_image()
		image.resize(image.get_width() / 2, image.get_height() / 2)
		image.save_png(dir.path_join("f_%06d.png" % (Time.get_ticks_msec() - started)))
		frames += 1
	print("EVIDENCE ", JSON.stringify({"clip": dir, "frames": frames, "seconds": seconds}))
