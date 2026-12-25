## The ground probe's locomotion frames (PIPELINE.md §15.1, §15.5): the Stand ↔ Walk cross-fade, one full `Walk` and
## one full `Jog_Fwd` cycle, and the Walk ↔ Jog switch, each frame dumped full for G-9w and each recorded with every
## locomotion clip's weight and playback position (PR S26-ad §2.1, §2.5). Split out of `pose_sheet.gd` (PR S26-ad
## N2, #803); `pose_sheet.gd` calls it from its ground mode and lends it its frame helpers (`_dump_frame`,
## `_ground_low`, `_deltas`, `_last_lift`, `_lift_stats`, `_mm`, the drawn poses `_poses`).
##
## Positions are read through `Human.clip_position`, weights through `Human.clip_weights`, which follow the client's
## tree layout, so what is recorded is what `ArmClearance` reads. A position that cannot be read is recorded as -1.
extends RefCounted

const FPS := 30.0
## The Stand ↔ Walk cross-fade (PR S26-ac AC-11): the blend position ramped to walking pace over 1 s, held 1 s,
## ramped back over 1 s, every frame full.
const BLEND_FRAMES := 90
## The Walk ↔ Jog switch (PR S26-ad §2.5, R2): `Human.set_gait` pins the blend to the walk or the jog point above
## walking pace and moves it at (walk + jog) / 2, so the speed is stepped across that threshold, from 2 % under it to
## 2 % over and back. Each step is dumped for `SWITCH_FRAMES` frames, which must cover the rate limiter's settle time
## (the largest change of the summed correction over `max_arm_deg_per_s`; `mwcast/arm_record.py` checks it), at
## each of `SWITCH_LEADS`: the frames the walk is held before the switch, so the two clips' positions at the switch
## differ from phase to phase (each is whatever it accumulated, §2.1).
const SWITCH_STEP := 0.02
const SWITCH_FRAMES := 15
const SWITCH_LEADS := [11, 20, 29, 37]
const CLIPS := ["Stand", "Walk", "Jog_Fwd"]

var sheet  # the pose sheet (a SceneTree script with no class name)
var h: Human


func _init(p_sheet: Variant, p_human: Human) -> void:
	sheet = p_sheet
	h = p_human


## Each locomotion clip's weight and position in the frame just drawn: {"w": [S, W, J], "pos": [S, W, J]}.
func sample() -> Dictionary:
	var w: Dictionary = h.clip_weights()
	var pos: Array = []
	for clip: String in CLIPS:
		var at: Variant = h.clip_position(clip)
		pos.append(float(at) if typeof(at) in [TYPE_FLOAT, TYPE_INT] else -1.0)
	return {"w": [w["Stand"], w["Walk"], w["Jog_Fwd"]], "pos": pos}


## A locomotion clip's identity and the positions of its dumped frames (the arm bake's index), like `stand_clip`.
func clip_block(clip: String, positions: PackedFloat32Array) -> Dictionary:
	var anim := h._player().get_animation(clip)
	return {"sha256": ArmClearance.clip_sha256(anim), "fps": FPS, "length_s": anim.length,
		"positions_s": Array(positions)}


## The cross-fade out of Stand and back (`blend:<k>`), with each frame's weights and positions.
func ramp(walk_mps: float, dump: Dictionary) -> Dictionary:
	var sk := h.skeleton
	var track: Array = []
	for k in BLEND_FRAMES:
		var t := k / FPS
		var v := walk_mps * minf(t, 1.0) if t < 2.0 else walk_mps * maxf(3.0 - t, 0.0)
		h.set_gait(v)
		await sheet.process_frame
		sheet._dump_frame(dump, "blend:%d" % k, true, sheet._poses[sk])
		track.append(sample())
	return {"frames": BLEND_FRAMES, "track": track}


## One full cycle of `Walk` and of `Jog_Fwd`, each played at its clip speed (rate 1) after one undumped cycle, every
## frame full (`walk:<k>`, `jog:<k>`): G-4w's floor readings, and per frame the clip's position (`walk_clip`,
## `jog_clip`). With `pose` (the 2D sprites' dump, `--dump-pose`) the walk cycle and its stride frames go into it.
func cycles(gset: Array, walk_mps: float, jog_mps: float, dump: Dictionary, pose: Variant) -> Dictionary:
	var sk := h.skeleton
	var hips := sk.find_bone("Hips")
	var out := {}
	for g in [["walk", "Walk", walk_mps], ["jog", "Jog_Fwd", jog_mps]]:
		h.set_gait(g[2])
		var period := roundi((h._player().get_animation(g[1]).length) * FPS)
		for i in period:
			await sheet.process_frame
		var g_lo := INF
		var g_lo_at := 0
		var g_lo_bone := ""
		var frame_hi := -INF
		var feet := [INF, INF]
		var h_lo := INF
		var h_hi := -INF
		var lifts := PackedFloat32Array()
		var positions := PackedFloat32Array()
		for k in period:
			await sheet.process_frame
			var poses: Array = sheet._poses[sk]
			var low: Array = sheet._ground_low(h, gset, poses)
			if low[0] < g_lo:
				g_lo = low[0]
				g_lo_at = k
				g_lo_bone = sk.get_bone_name(low[3]) if low[3] >= 0 else ""
			frame_hi = maxf(frame_hi, low[0])
			feet[0] = minf(feet[0], low[1])
			feet[1] = minf(feet[1], low[2])
			var hy := (sk.global_transform * (poses[hips] as Transform3D)).origin.y - h.global_position.y
			h_lo = minf(h_lo, hy)
			h_hi = maxf(h_hi, hy)
			lifts.append(sheet._last_lift(h))
			var at: Variant = h.clip_position(g[1])
			positions.append(float(at) if typeof(at) in [TYPE_FLOAT, TYPE_INT] else -1.0)
			sheet._dump_frame(dump, "%s:%d" % [g[0], k], true, poses)
			if g[0] == "walk" and pose != null:
				_walk_sheet(pose, k, float(g[2]), period, poses)
		out[g[0]] = {"min_mm": sheet._mm(g_lo), "min_at_frame": g_lo_at, "min_bone": g_lo_bone,
			"frame_low_max_mm": sheet._mm(frame_hi),
			"foot_contact_mm": [sheet._mm(feet[0]), sheet._mm(feet[1])],
			"hips_m": [snappedf(h_lo, 0.0001), snappedf(h_hi, 0.0001)],
			"frames": period, "lift_mm": sheet._lift_stats(lifts)}
		out["%s_clip" % g[0]] = clip_block(g[1], positions)
	return out


## The 2D walk sheet's frames (2D walk cycle design): every walk frame at 30 fps, the distance one cycle covers at
## this gait (so the client advances frames by metres walked), and the largest left-foot-forward and
## right-foot-forward separations (the stride frames for the 2D sprites).
func _walk_sheet(pose: Dictionary, k: int, speed: float, period: int, poses: Array) -> void:
	var sk := h.skeleton
	if k == 0:
		pose["walk_cycle"] = []
		pose["walk_cycle_m"] = speed * float(period) / FPS
		# world metres per unit of the export: the renderer works in the export's units
		pose["body_scale"] = h._inst.global_transform.basis.get_scale().y
	(pose["walk_cycle"] as Array).append(sheet._deltas(h, poses))
	var sep := ((poses[sk.find_bone("LeftFoot")] as Transform3D).origin
		- (poses[sk.find_bone("RightFoot")] as Transform3D).origin).z
	if sep > float(pose.get("_sep_a", -INF)):
		pose["_sep_a"] = sep
		pose["stride_a"] = sheet._deltas(h, poses)
	if sep < float(pose.get("_sep_b", INF)):
		pose["_sep_b"] = sep
		pose["stride_b"] = sheet._deltas(h, poses)


## The Walk ↔ Jog switch as the client draws it (`switch:<n>`, numbered through): at each lead, the walk held, then
## the speed stepped over the threshold (walk -> jog) for `SWITCH_FRAMES` frames, then back under it (jog -> walk)
## for as many, with the rate limiter running as in the client. Each frame's direction, lead, frame since the step,
## weights and positions are recorded.
func switch(walk_mps: float, jog_mps: float, dump: Dictionary) -> Dictionary:
	var sk := h.skeleton
	var mid := 0.5 * (walk_mps + jog_mps)
	var under := mid * (1.0 - SWITCH_STEP)
	var over := mid * (1.0 + SWITCH_STEP)
	var track: Array = []
	var n := 0
	for lead: int in SWITCH_LEADS:
		h.set_gait(under)
		for i in lead:
			await sheet.process_frame
		for step in [["walk-jog", over], ["jog-walk", under]]:
			h.set_gait(step[1])
			for k in SWITCH_FRAMES:
				await sheet.process_frame
				sheet._dump_frame(dump, "switch:%d" % n, true, sheet._poses[sk])
				var s := sample()
				s["dir"] = step[0]
				s["lead"] = lead
				s["since"] = k
				track.append(s)
				n += 1
	return {"frames": n, "window": SWITCH_FRAMES, "speeds_mps": [under, over], "track": track}
