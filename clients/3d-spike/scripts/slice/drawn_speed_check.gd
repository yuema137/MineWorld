extends SceneTree

## Other people are drawn walking at the world's speed × the time scale (`pr-research-parity.md` §4.6,
## D-RP-7, `ARC-391`). Prints `PASS <case>` or `FAIL <case>: <why>` per case and exits 1 on any failure.
##
##   godot --headless --path clients/3d-spike --script res://scripts/slice/drawn_speed_check.gd
##
## A real `SliceFigures` draws one person whom a scripted world walks east at 1.34 m per world second:
## a stride every 1 / scale wall seconds, observed every 100 ms as a server sends frames, each
## observation carrying the `drawn_speed` the link derives from `walking.speed_mm_s` × the time scale
## (`slice_link.gd`). The figure's drawn position is sampled every frame against the wall clock.
## Cases, at scales 1 and 12:
##   drawn speed   the distance drawn over the wall time of the frames the figure walked is 1.34 × scale, ± 5 %
##                 (one frame's own speed jitters on a loaded machine: the engine moves it by the frame before)
##   gait rate     the gait plays at the drawn speed: the clip's authored speed × its playback rate is
##                 the drawn speed, ± 5 % (`Human.set_gait`)
##   walk clip     the walk is drawn with the walk clip, never the jog: a time-lapse of a walk (a figure that has
##                 caught up with the newest position stands for a frame)
##   foot contact  over the frames after the first stride, the lower foot is on the floor: neither foot sinks more
##                 than 5 mm and the lower one floats at most 20 mm (`contact_tolerances.json`: `floor.sink.foot`,
##                 `floor.float.walk_frame`), read after every modifier

const WORLD_SPEED := 1.34
const OBSERVE_EVERY_S := 0.1
const STRIDES := 12
const SINK_M := 0.005
const FLOAT_M := 0.020

var _failed := false


func _init() -> void:
	await process_frame
	for scale in [1, 12]:
		await _walk(scale)
	await SliceQuit.when_drained(self, 1 if _failed else 0)


func _check(ok: bool, name: String, why: String) -> void:
	if ok:
		print("PASS ", name)
	else:
		_failed = true
		print("FAIL %s: %s" % [name, why])


func _walk(scale: int) -> void:
	var holder := Node3D.new()
	root.add_child(holder)
	var camera := Camera3D.new()
	holder.add_child(camera)
	camera.position = Vector3(0, 1.7, 6)
	camera.make_current()
	Build.slab(holder, 0.0, 0.0, 60.0, 8.0, -0.4, 0.4, null, 0.0, true)
	var figures := SliceFigures.new()
	figures.world_root = holder
	figures.time_scale = scale
	holder.add_child(figures)
	var drawn := WORLD_SPEED * scale
	var at := Vector3.ZERO
	figures.observe({"7": _seen(at, drawn)})
	await process_frame
	var figure: NPC = figures.nodes["7"]
	var lows: Array[float] = []
	var clips := {}
	var read_feet := func() -> void:
		var body := figure.body
		var walked := figure.global_position.x
		if walked < WORLD_SPEED or walked > WORLD_SPEED * (STRIDES - 1):
			return
		var by := body._ground.points_by_side()
		var low := INF
		for side: String in ["left", "right"]:
			for p: Vector3 in (by[side] as PackedVector3Array):
				low = minf(low, (body.global_transform * p).y)
		lows.append(low)
		var weights := body.clip_weights()
		for clip: String in weights:
			if float(weights[clip]) > 0.01:
				clips[clip] = int(clips.get(clip, 0)) + 1
	if figure.body != null and figure.body.skeleton != null:
		figure.body.skeleton.skeleton_updated.connect(read_feet)
	var stride_s := 1.0 / scale
	var started := Time.get_ticks_usec()
	var next_stride := stride_s
	var next_observe := 0.0
	var strides := 0
	var walked_m := 0.0
	var walked_s := 0.0
	var walked_frames := 0
	var rates: Array[float] = []
	var last := figure.global_position
	var last_us := started
	var goal := at
	var end_s := STRIDES * stride_s + 3.0
	while true:
		await process_frame
		var now_us := Time.get_ticks_usec()
		var t := float(now_us - started) / 1e6
		while strides < STRIDES and t >= next_stride:
			at += Vector3(WORLD_SPEED, 0, 0)
			strides += 1
			next_stride += stride_s
		if t >= next_observe:
			goal = at
			figures.observe({"7": _seen(at, drawn if strides < STRIDES else 0.0)})
			next_observe += OBSERVE_EVERY_S
		var here := figure.global_position
		var moved := Vector2(here.x - last.x, here.z - last.z).length()
		var short := Vector2(goal.x - here.x, goal.z - here.z).length()
		if moved > 1e-6 and short > 1e-4 and now_us > last_us:
			walked_m += moved
			walked_s += float(now_us - last_us) / 1e6
			walked_frames += 1
			var rate := _gait(figure)
			if rate >= 0.0:
				rates.append(rate)
		last = here
		last_us = now_us
		if t > end_s:
			break
	rates.sort()
	var mean := walked_m / maxf(walked_s, 1e-6)
	print("EVIDENCE {\"scale\": %d, \"want_m_s\": %.3f, \"mean_m_s\": %.3f, \"frames\": %d}"
		% [scale, drawn, mean, walked_frames])
	_check(walked_frames >= 10 and absf(mean - drawn) <= 0.05 * drawn, "drawn speed at %dx" % scale,
		"%.3f m/s over %d frames, want %.3f ± 5 %%" % [mean, walked_frames, drawn])
	if rates.is_empty():
		_check(false, "gait rate at %dx" % scale, "the figure's body has no gait to read")
	else:
		var gait: float = rates[rates.size() / 2]
		_check(absf(gait - drawn) <= 0.05 * drawn, "gait rate at %dx" % scale,
			"clip speed × rate %.3f m/s, want %.3f ± 5 %%" % [gait, drawn])
	_check(clips.has("Walk") and not clips.has("Jog_Fwd"), "walk clip at %dx" % scale, "frames by clip %s" % clips)
	lows.sort()
	var sink: float = -lows[0] if not lows.is_empty() else INF
	var floating: float = lows[-1] if not lows.is_empty() else INF
	print("EVIDENCE {\"scale\": %d, \"foot_frames\": %d, \"sink_mm\": %.2f, \"float_mm\": %.2f}"
		% [scale, lows.size(), sink * 1000.0, floating * 1000.0])
	_check(lows.size() >= 10 and sink <= SINK_M and floating <= FLOAT_M, "foot contact at %dx" % scale,
		"%d frames, sink %.1f mm (at most 5), float %.1f mm (at most 20)" % [lows.size(), sink * 1000.0, floating * 1000.0])
	holder.queue_free()
	await process_frame


func _seen(at: Vector3, drawn: float) -> Dictionary:
	return {"at": at, "yaw": PI * 0.5, "label": "Walker", "drawn_speed": drawn}


## The speed the figure's gait is played at: the blended clip's authored speed × its playback rate, read
## from the body's animation tree; -1 when the body has none.
func _gait(figure: NPC) -> float:
	var body := figure.body
	if body == null or body.get("_tree") == null:
		return -1.0
	var tree: AnimationTree = body.get("_tree")
	var blend: float = tree.get("parameters/move/Locomotion/blend_position")
	var rate: float = tree.get("parameters/move/Rate/scale")
	# `set_gait` reads the speed in the body's own scale (a figure built shorter or taller plays faster or
	# slower): back to metres per second of the drawn figure.
	return blend * rate * maxf(body.scale.y, 0.01)
