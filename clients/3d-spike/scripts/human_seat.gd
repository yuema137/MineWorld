## The seat logic of one `Human` (PR S34-f, split out of `human.gd` after the red-team review of #608): sitting
## down and getting up on the recorded clips with the fit of SD-34f-2 / I-34f-7 (pelvis height, the take's path
## scaled to the depth, the feet grounded and stepped), the measurements a seat needs on this body (the sets' seated
## loops, the grounded hips-over-seat, the hip flexion over the played clips, the reach), the `cut` rule, and the
## settle. `Human` owns one and delegates its public seat calls to it, as it does the foot grounding
## (`foot_grounding.gd`) and the joint readings (`joint_angles.gd`). Moved as it was; no behaviour changed.
class_name HumanSeat
extends RefCounted

## The body this seat logic drives.
var h: Human


func _init(body: Human) -> void:
	h = body


var _sitting := false
## An ordinary chair's seat height, metres: a seat's height where no depiction says it (`MineWorldSitRule.pose_of`; chairs
## are 0.42 to 0.47 m, docs/VISUAL_SLICE.md section 3.4), and the one every body of the cast is gated on.
const CHAIR_SEAT_M := 0.45
var _seat_y := CHAIR_SEAT_M
## The seat being sat on ([method sit_on]): its surface height, and the two hips-over-seat values the fit's height
## takes -- the take's own (the feet ungrounded) and the grounded one ([method _measure_seat_grounded], the feet on
## the floor by `DEP-144`'s IK) -- and which of them [member _seat_y] holds now. The fit uses the grounded value only
## while the IK actually stands the feet on a drawn floor ([method feet_on_floor]); where it does not (no floor drawn
## under the feet, or beyond the IK's camera distance), the take's own (PR S34-f §15, Lakeside 2026-11-30).
var _seat_surface := 0.0
var _seat_over_take := -1.0
var _seat_over_ik := -1.0
var _seat_ik_on := true
## The seat being sat on or left: the set (`SIT_SETS` key), the phase ("" standing, "down", "idle", "up",
## "off": a cut seat left by the cross-fade, "measure"), and how far forward of the body's node the clip's own path
## starts or ends (Human-local metres,
## the depth the depiction asks for; 0: no slide).
var _seat_set := "chair"
var _seat_phase := ""
var _seat_depth := 0.0
## Whether whoever asked for a cut seat to be left waits to hear that it is ([method stand], `animate`).
var _tells_off := false
## Whether the sitting-down clip has been entered since it was requested (until then the seated loop the state
## machine may still show from a measurement is not the transition's end).
var _seat_left_move := false
## Per set, measured once on this body in the seated loop's first frame: the hips joint's height in skeleton space
## and how far it stands above the body's own lowest seat vertex (`SeatContact`).
var _seat_hips: Dictionary = {}
var _seat_over: Dictionary = {}
## Each sit's, stand's and measurement's number ([method _overtake]): one whose number is no longer the last was
## overtaken while it measured. It ends at its next wait, leaves the body alone and stores nothing it had not finished.
var _sit_gen := 0
## Whether this body is being measured now, hidden and in poses of its own ([method sit_on], [method premeasure]); one
## measurement at a time. What the skeleton shows then is not where the person is (#903: the player's first-person eye
## followed it, down by up to 55 cm and up again).
var measuring := false
## Whether the body was shown before that hid it.
var _shown := true
## The process modes of the tree and the skeleton while [method _each_step] plays the body by hand; empty otherwise.
var _by_hand: Array = []
## The look's cache entry whose `busy` counts this body's [method premeasure]; empty when it counts none.
var _counted: Dictionary = {}
## Per set, measured with them: the seat height the body's take reaches, metres ([method seat_reach]); a measurement
## of the drawn body, not a rule (the server decides who may sit where).
var _take_seat_m: Dictionary = {}
## "<set>@<surface mm>" -> the hips-over-seat as drawn with the feet grounded ([method _measure_seat_grounded]).
var _seat_grounded: Dictionary = {}
## The seat measurements of one look at one scale ("<look>@<scale>" -> { over, hips, grounded, busy }), shared by every
## body drawn with that look (S34-f C4): a hidden copy measures them when the look is first drawn
## ([method premeasure]), so the shown body never hides to measure. `busy` counts measurements under way.
static var _seat_cache := {}
## Whether [method sit_on] waits for a hidden copy of this look that is still measuring it ([method premeasure]), rather
## than hide this body and measure what the seat needs itself. A copy takes some 20 s over every seat of a world, and
## one seat some 6 s: a person seen by others waits, the player, who asked to sit, does not (#903).
var waits_for_copy := true
## How far the drawn body is from standing (0) to seated (1), by its hips ([method _fit_seat]).
var share := 0.0
## How far the drawn body is still to be raised (metres) before it is at its seated height ([method _fit_seat]).
var still_to_rise := 0.0
## Whether the seat being sat on was `cut` for this body ([method seat_cut]): then it is also left without a clip.
var _seat_was_cut := false


## Sit with the `Hips` joint `seat_y` high, at once (the seated loop of the set whose take sits that high; no
## transition). The pose sheet and the preview use it; a seat surface goes through [method sit_on].
func sit(seat_y := 0.45) -> void:
	_overtake()
	_seat_set = _set_for_hips(seat_y)
	_enter_seat()
	_seat_over_take = -1.0
	_seat_over_ik = -1.0
	_seat_y = seat_y
	_seat_phase = "idle"
	_seat_depth = 0.0
	h._play("%s_idle" % _seat_set, true)
	if h.is_inside_tree():
		_settle_seat()


## Sit with the body's own seat (its lowest buttock or thigh vertex, `SeatContact`) on a surface `surface_y` high,
## in the body's parent's frame (S33-f; S34-f SD-34f-2). The body's node stands at the pelvis point, facing the
## seat's facing. `animate`: the recorded `SitDown` plays, the body starting `depth_m` in front of the node (where
## the person stood, the sit point's `at`) and following the take's own path to the seat; otherwise the seated loop
## starts at once. Awaitable; returns the hips-over-seat height used, or -1 when it could not be measured (then the
## joint is at `surface_y`).
##
## Fit, never author (I-34f-7): the clip is moved, never posed. The pelvis is offset vertically so the body's own
## seat vertex lands on the surface (blended in step with the take's own pelvis descent), the take's horizontal path
## is scaled to the depth, and nothing else.
func sit_on(surface_y: float, animate := false, depth_m := 0.0) -> float:
	if not h.is_inside_tree() or h._tree == null:
		sit(surface_y)
		return -1.0
	# a hidden copy of this look may be measuring it ([method premeasure]): wait for it rather than hide this body
	# Meanwhile a body about to sit down stands where the clip will start (the sit point, `depth_m` in front of the
	# node); one to be placed seated at once is not drawn standing in the seat.
	var entry := _bind_seat_cache()
	if not _sitting and not measuring:
		_stood_on = _ground_now()
	# a stand asked for while this sit is still measuring cancels it ([method stand]), as another sit does: checked
	# after every wait
	var gen := _overtake()
	measuring = true
	_shown = h._inst.visible
	if waits_for_copy and int(entry["busy"]) > 0:
		if animate:
			h._inst.position = Vector3(0.0, -h._ground.sole_y if h._ground else 0.0, depth_m / maxf(h.scale.y, 0.01))
		else:
			h._inst.visible = false
		for i in PREMEASURE_WAIT_FRAMES:
			if int(entry["busy"]) <= 0:
				break
			await h.get_tree().process_frame
			if _ended(gen):
				return -1.0
		h._inst.visible = _shown
	_enter_seat()
	# every set first: the set a seat takes is chosen by the takes' seat heights measured on this body, and its reach
	# decides the cut ([method set_for_surface])
	for kind: String in Human.SIT_SETS:
		await _measure_seat(kind)
		if _ended(gen):
			return -1.0
	var over := await _measure_seat(set_for_surface(surface_y))
	_seat_surface = surface_y
	_seat_over_take = over
	# a seat this body's legs do not reach from is `cut` whatever the clips do: no clip measurement
	var reached := not seat_unreached(surface_y)
	if over > 0.0 and h._feet != null:
		over = await _measure_seat_grounded(surface_y, over)
		if _ended(gen):
			return -1.0
	_seat_over_ik = over
	_seat_ik_on = true
	if reached and over > 0.0:
		await _measure_seat_flexion(surface_y, over)
		if _ended(gen):
			return -1.0
	# a seat where the played clips would bend this body's hip past its range is `cut` for it: taken in one frame, no
	# clip played through it ([method seat_cut])
	_seat_was_cut = seat_cut(surface_y)
	measuring = false
	if _seat_was_cut:
		animate = false
	_seat_y = surface_y + (over if over > 0.0 else 0.0)
	_seat_ik_on = true
	_seat_depth = depth_m / maxf(h.scale.y, 0.01) if animate else 0.0
	if animate:
		_seat_phase = "down"
		_seat_left_move = false
		h._play("%s_down" % _seat_set, false)
		_fit_seat()   # at the clip's start in this very frame: the node is on the seat already
	else:
		# placed in one frame (a cut seat, a person first seen seated): the state machine's own `move` -> seated-loop
		# transition cross-fades into the loop over `SEAT_XFADE_S`, as every other seat transition does, and the fit's
		# height follows the drawn hips over it ([method _fit_seat]); a switch at once popped the pose (the clavicles'
		# -9.8 deg on the placed loop's first frame; coordinator decision of 2026-12-01)
		_seat_phase = "idle"
		h._play("%s_idle" % _seat_set, false)
		_fit_seat()
	return over


## A new sit, stand or measurement begins: what is still being measured on this body ends here, unfinished. The body
## stands on its node, shown again if it was, with nothing of the hidden poses left on it. Returns the new one's number.
func _overtake() -> int:
	_sit_gen += 1
	_uncount()
	if not measuring:
		return _sit_gen
	measuring = false
	_quiet = false
	_play_by_hand(false)
	_reference_floor(false)
	if h._feet:
		h._feet.set_enabled(false)   # what the IK carried belongs to the hidden pose
	_leave_seat()
	h._play(Human.MOVE_STATE, true)
	if h.is_inside_tree():
		h._tree.advance(0.0)   # the standing pose now: the body may be shown in this very frame
	h._inst.visible = _shown
	return _sit_gen


## This body's [method premeasure] no longer counts as a measurement of its look under way.
func _uncount() -> void:
	if not _counted.is_empty():
		_counted["busy"] = int(_counted["busy"]) - 1
		_counted = {}


## After every wait of measurement `gen`: whether it has ended meanwhile -- overtaken ([method _overtake]), or the body
## freed or taken out of the scene (a player changing body, a world torn down). It then touches nothing any more.
func _ended(gen: int) -> bool:
	if gen != _sit_gen:
		return true
	if not is_instance_valid(h):
		_sit_gen += 1
		measuring = false
		_uncount()
		return true
	if not h.is_inside_tree():
		_overtake()
		return true
	return false


## Awaitable: until the seated pose has settled after [method sit_on] -- the tree, the pelvis offset and the foot
## grounding's IK, which ramps in over some frames and lifts the thighs as it does -- by the rule
## [method _measure_seat_grounded] uses: the body's lowest seat vertex unchanged (0.5 mm) over two frames running,
## after at least ten frames and at most forty. A check of the seated contact reads it after this, not at once.
## And never before the engine's cross-fade into the seated loop has had its time (`Human.SEAT_XFADE_S`): counted in
## frames alone, a fast frame rate (a headless run, ~300 frames/s) read a body placed in one frame mid-fade (PR S34-f
## §15 session 14: greta-novak 4.5 mm off the windowed reading).
func seat_settled_pose() -> void:
	var low := INF
	var calm := 0
	var t := 0.0
	var k := 0
	while true:
		await h.skeleton.skeleton_updated
		t += h.get_process_delta_time()
		var now := SeatContact.lowest(h)
		calm = calm + 1 if absf(now - low) < 0.0005 else 0
		low = now
		k += 1
		if t >= Human.SEAT_XFADE_S and ((k >= 10 and calm >= 2) or k >= 40):
			return


## Awaitable: until the seated loop starts over (its play position wraps, the take's own loop point), resuming inside
## that skeleton update, after every modifier: a check that reads the seated pose then reads it at the same instant of
## the loop whatever the frame rate or the window (red team F2, PR S34-f §15 session 14: read on the first calm frame,
## a loop whose seat contact moves 10-14 mm gave two run modes 4.6 mm apart). At most two loops' time; false when the
## loop did not wrap in it (the caller reads the pose it has, and says so).
func seat_loop_start() -> bool:
	var playback := h._tree.get("parameters/playback") as AnimationNodeStateMachinePlayback
	var idle := "%s_idle" % _seat_set
	var length := (Human._sit_clips(_seat_set)["SitIdle"] as Animation).length
	var last := -1.0
	var t := 0.0
	while t <= 2.0 * length:
		await h.skeleton.skeleton_updated
		t += h.get_process_delta_time()
		if String(playback.get_current_node()) != idle:
			last = -1.0
			continue
		var now := playback.get_current_play_position()
		if last >= 0.0 and now < last:
			return true
		last = now
	return false


## How high above the body's node the ground is that it stood on, or will stand on: a street's bench stands on a pavement
## 14 cm above the place's floor. Standing, `GroundContact` lifts the hips by it; seated it does not, and the body fell by it
## in the first frame of sitting down (#1121). It passes into the seat's height as the pose does ([method _fit_seat]).
var _stood_on := 0.0


func _ground_now() -> float:
	if h._ground == null or not h._ground.active:
		return 0.0
	return GroundContact.lift_for(0.0, 0.0, h._ground.ground_left, h._ground.ground_right, 0.0)


## Stand again after sitting. `animate`: the recorded `StandUp` plays and the body follows the take's path out to
## `depth_m` in front of the node; at its end [signal seat_settled] reports where the body stands. Otherwise the
## body stands on the node: at once, or from a cut seat over the cross-fade it was taken by, after which an `animate`
## caller hears that standing ended. Asked for while the body is still going down, the sitting-down clip plays on to its
## end first (the machine has no other way out of it) and the getting-up clip follows. While the sit is still being measured nobody has seen it sit: it stands at once,
## `depth_m` in front as if it had got up, and an `animate` caller hears that standing ended (a player once stayed held
## for good, waiting for it).
func stand(animate := false, depth_m := 0.0) -> void:
	# a sit still measuring ([method sit_on]) is cancelled: it must not seat the body after this
	var was_measuring := measuring
	_overtake()
	if was_measuring:
		if animate:
			h.seat_settled.emit("up", h.global_transform.basis * Vector3(0.0, 0.0, depth_m / maxf(h.scale.y, 0.01)))
		return
	if not _sitting:
		return
	if animate and _seat_phase == "down" and not _seat_left_move:
		# the machine has not begun the clip: asked on, it would take its way through the seated loop. Nobody has seen
		# the body go down
		_leave_seat()
		h._play(Human.MOVE_STATE, true)
		h.seat_settled.emit("up", h.global_transform.basis * Vector3(0.0, 0.0, depth_m / maxf(h.scale.y, 0.01)))
		return
	if animate and h._tree != null and _seat_phase in ["idle", "down"] and not _seat_was_cut:
		_seat_depth = depth_m / maxf(h.scale.y, 0.01)
		if _seat_phase == "idle":
			_stood_on = _ground_now()
		_seat_phase = "up"
		h._play("%s_up" % _seat_set, false)
		return
	if _seat_phase == "off":
		_tells_off = _tells_off or animate
		return
	if _seat_was_cut and _seat_phase == "idle" and _drawn_state() == "%s_idle" % _seat_set:
		# left as it was taken: the pose cross-fades and the height follows the drawn hips ([method _fit_seat]). Left in
		# one frame, the body stood while the limit on the legs' turning still held them as on the seat (#1169).
		# `_stood_on` stays the ground it sat down from: the feet's ground now is the plane they hang at
		_seat_phase = "off"
		_tells_off = animate
		h._play(Human.MOVE_STATE, false)
		return
	_leave_seat()
	h._play(Human.MOVE_STATE, true)
	if animate and _seat_was_cut:
		# nobody has seen it seated: a caller that asked for the clip still hears that standing ended
		h.seat_settled.emit("up", Vector3.ZERO)


## The state the machine draws now, or fades into.
func _drawn_state() -> String:
	if h._tree == null:
		return ""
	return String((h._tree.get("parameters/playback") as AnimationNodeStateMachinePlayback).get_current_node())


## The most hip flexion, degrees (the higher side), this body reaches over the recorded clips played onto a seat
## surface `surface_y` high with the fit applied ([method _measure_seat_flexion]), or -INF while that seat has not been
## measured for this look.
func seat_flexion(surface_y: float) -> float:
	var flex: Dictionary = _bind_seat_cache()["flex"]
	var key := _seat_key(surface_y)
	return float(flex.get(key, -INF))


## While this body measures itself hidden on a seat ([method _measure_seat_grounded], [method _measure_seat_flexion]):
## its feet stand on the floor node's own level plane at any camera distance (`FootGrounding.reference_floor`), the
## surroundings the seat gate measures in, so a look's measurement of a seat is one number wherever it is taken.
func _reference_floor(on: bool) -> void:
	if h._feet != null:
		h._feet.reference_floor = on


## Whether a seat surface `surface_y` metres high is `cut` for this body (coordinator decision (iii), 2026-11-30, the
## reading of the operator's h3 ruling; PR S34-f §5.4, §15): the recorded clips, played onto this seat with the fit
## applied, would bend this body's hip past the cited range's end (`JointAngles.ranges()`, `hip_flexion` max; AAOS
## 120°). A cut seat is taken in one frame -- the seated loop at once, no recorded transition played through it -- as
## §5.4's chair `cut` already is; the seat itself stays the server's. Unmeasured: not cut. No bound is set here.
##
## Also `cut` (coordinator decision D-s4-1, 2026-11-30): a seat this body's legs do not reach the floor from on the
## set it takes ([method seat_unreached]; the set by SD-34f-2's rule, decision 2 of 2026-12-01) -- its seated feet
## would hang over the floor.
func seat_cut(surface_y: float) -> bool:
	if seat_unreached(surface_y):
		return true
	var bound: Array = JointAngles.ranges().get("hip_flexion", [])
	return bound.size() == 2 and seat_flexion(surface_y) > float(bound[1])


## This body's reach on the seat set `kind` (metres), or -1 while that set is not measured on it: the seat height
## from which the take's own seated pose, on this body's legs, just stands the soles on the floor -- the height of
## the body's lowest seat vertex (`SeatContact`) over its lowest sole (`GroundContact`'s support points) in the
## take's seated loop, IK off ([method _measure_seat]). Both takes rest the feet on the floor
## ([constant SIT_FEET_ON_FLOOR]); on a seat higher than the reach the feet hang by the difference, on a lower one the
## foot grounding raises them (`DEP-144`, fit (c) and (d)).
func seat_reach(kind: String) -> float:
	_bind_seat_cache()
	return float(_take_seat_m.get(kind, -1.0))


## Whether this body's legs do not reach the floor from a seat `surface_y` high on the set the seat takes ([method
## set_for_surface]; D-s4-1's cut, with the set chosen by SD-34f-2's rule, coordinator decision 2 of 2026-12-01): every
## set measured and that set's reach below the seat. Unmeasured: false.
func seat_unreached(surface_y: float) -> bool:
	_bind_seat_cache()
	if _take_seat_m.size() < Human.SIT_SETS.size() or _seat_over.size() < Human.SIT_SETS.size():
		return false
	var r := float(_take_seat_m[set_for_surface(surface_y)])
	return r >= 0.0 and r < surface_y


## The most frames [method sit_on] waits for a hidden copy's measurement of its look before measuring itself (a copy
## freed mid-way never finishes): per seat height a measurement takes at most four rounds of forty frames (the grounded
## seat) and the recorded clips once (under 8 s, 480 frames at 60 per second); the depiction files hold two or three
## heights, and the sets' own measurements take a few frames more.
const PREMEASURE_WAIT_FRAMES := 2400


## This body's entry in [member _seat_cache], its measurement dictionaries bound to the shared ones.
func _bind_seat_cache() -> Dictionary:
	var key := "%s@%.4f" % [h._look, h.scale.y]
	if not _seat_cache.has(key):
		_seat_cache[key] = {"over": {}, "hips": {}, "reach": {}, "grounded": {}, "flex": {}, "busy": 0}
	var e: Dictionary = _seat_cache[key]
	_seat_over = e["over"]
	_take_seat_m = e["reach"]
	_seat_hips = e["hips"]
	_seat_grounded = e["grounded"]
	return e


## The key of one seat's measurements in the look's cache: the set the seat takes and its surface height (mm).
func _seat_key(surface_y: float) -> String:
	return "%s@%d" % [set_for_surface(surface_y), roundi(surface_y * 1000.0)]


## Whether every seat height of `heights` is already measured for this look (so no copy is needed).
func seats_measured(heights: Array) -> bool:
	var e := _bind_seat_cache()
	if (e["over"] as Dictionary).size() < Human.SIT_SETS.size():
		return false
	for height: float in heights:
		var key := _seat_key(height)
		if not (e["grounded"] as Dictionary).has(key):
			return false
		if not (e["flex"] as Dictionary).has(key) and not seat_unreached(height):
			return false
	return true


## Measure, on this body, every seat set and every seat height of `heights` (metres) as [method sit_on] would, into
## the look's shared cache: the sets' seated loops, the grounded hips-over-seat and the hip flexion over the played
## clips ([method seat_cut]). Meant for a hidden copy of a body (S34-f C4: never shown, freed afterwards), so the shown
## bodies of the look sit without hiding to measure; awaitable. The gate (`tools/sit_gates.gd`) measures its bodies
## the same way before it plays a seat.
func premeasure(heights: Array) -> void:
	if not h.is_inside_tree() or h._tree == null:
		return
	var gen := _overtake()
	measuring = true
	_shown = h._inst.visible
	_counted = _bind_seat_cache()
	_counted["busy"] = int(_counted["busy"]) + 1
	# A body freed while it is measured takes this seat with it, and the engine drops a waiting function without a word:
	# its look would count as being measured for good, and everybody with that look would wait for nobody.
	if not h.tree_exiting.is_connected(_uncount):
		h.tree_exiting.connect(_uncount)
	await _measure_all(heights, gen)
	if _ended(gen):
		return
	_uncount()
	measuring = false
	_leave_seat()
	h._play(Human.MOVE_STATE, true)
	h._inst.visible = _shown


## The measurements of [method premeasure], until they are done or measurement `gen` ends.
func _measure_all(heights: Array, gen: int) -> void:
	h._inst.visible = false
	_enter_seat()
	for kind: String in Human.SIT_SETS:
		await _measure_seat(kind)
		if _ended(gen):
			return
	for height: float in heights:
		_seat_set = set_for_surface(height)
		var over: float = _seat_over.get(_seat_set, -1.0)
		_seat_surface = height
		_seat_over_take = over
		if over > 0.0 and h._feet != null:
			over = await _measure_seat_grounded(height, over)
			if _ended(gen):
				return
		_seat_over_ik = over
		_seat_ik_on = true
		if over > 0.0 and not seat_unreached(height):
			await _measure_seat_flexion(height, over)
			if _ended(gen):
				return


## The time between two poses of a measurement, seconds: a drawn frame at 60 frames a second, whatever the machine draws.
const MEASURE_STEP_S := 1.0 / 60.0
## The most steps taken in one drawn frame. A machine slower than 7.5 frames a second measures for longer, not differently.
const MEASURE_STEPS_A_FRAME := 8


## Awaitable: this body played by hand in steps of [constant MEASURE_STEP_S], about as many in a drawn frame as its time
## holds, until `read` returns true or `most` steps are done. `read` is called at each step inside the skeleton's update,
## after every modifier: outside it the poses are the animation's. Read once per drawn frame instead, a pose depended on
## the frame rate (#899). Each step is what a frame does, in its order: the ground, the seat's fit, the animation, the
## modifiers. The tree's node is disabled, not switched to manual playback: that switch starts its state machine again, and
## the clip just asked for is dropped (the body was then measured standing). Returns false when the measurement ended
## during a wait ([method _ended]): what was read until then is worth nothing, and the body must not be touched.
func _each_step(most: int, read: Callable) -> bool:
	var gen := _sit_gen
	var skeleton := h.skeleton
	_play_by_hand(true)
	var at := {"done": false, "stepping": false}
	var on_update := func() -> void:
		if at["stepping"] and not at["done"]:
			at["done"] = read.call()
	skeleton.skeleton_updated.connect(on_update)
	var taken := 0
	while not at["done"] and taken < most:
		await h.get_tree().process_frame
		if _ended(gen):
			if is_instance_valid(skeleton):
				skeleton.skeleton_updated.disconnect(on_update)
			return false
		var due := clampi(roundi(h.get_process_delta_time() / MEASURE_STEP_S), 1, MEASURE_STEPS_A_FRAME)
		for i in mini(due, most - taken):
			if h._feet:
				h._feet.find_ground()
			h._seat_frame()
			at["stepping"] = true
			h._tree.advance(MEASURE_STEP_S)
			h.skeleton.advance(MEASURE_STEP_S)
			# the update is otherwise left to the end of the frame
			h.skeleton.notification(Skeleton3D.NOTIFICATION_UPDATE_SKELETON)
			at["stepping"] = false
			taken += 1
			if at["done"]:
				break
	skeleton.skeleton_updated.disconnect(on_update)
	_play_by_hand(false)
	return true


## The tree and the skeleton stand still for [method _each_step] (`on`), or run by themselves again as before.
func _play_by_hand(on: bool) -> void:
	if on == not _by_hand.is_empty():
		return
	if on:
		_by_hand = [h._tree.process_mode, h.skeleton.modifier_callback_mode_process]
		h._tree.process_mode = Node.PROCESS_MODE_DISABLED
		h.skeleton.modifier_callback_mode_process = Skeleton3D.MODIFIER_CALLBACK_MODE_PROCESS_MANUAL
	else:
		h._tree.process_mode = _by_hand[0]
		h.skeleton.modifier_callback_mode_process = _by_hand[1]
		_by_hand = []
	if h._feet:
		h._feet.step_s = MEASURE_STEP_S if on else -1.0


## Whether a hidden measurement plays the clips ([method _measure_seat_flexion]): the clips' ends are then not
## reported ([signal seat_settled]).
var _quiet := false


## The most hip flexion (degrees, the higher side) over the recorded clips of the seat's set -- `SitDown`, the seated
## loop once, `StandUp` -- played hidden onto a surface `surface_y` high with the fit applied (I-34f-7: pelvis height
## `over` above the surface, the planted feet grounded and stepped forward by `FootGrounding`), each step read after
## every modifier, by `JointAngles.hip_flexion` (the gate's own reading). The frames of `SitDown` drawn while the
## cross-fade out of the standing loop runs are left out, as the gate judges them by the standing loop's rows
## (operator ruling 2026-11-29). With no slide (depth 0): the take's horizontal path moves the whole body and the
## floor, not a joint. Measured on the reference floor ([method _reference_floor]), so it is the seat gate's number
## wherever the body stands. Cached per look and seat ([method _seat_key]); awaitable.
func _measure_seat_flexion(surface_y: float, over: float) -> float:
	var flex: Dictionary = _bind_seat_cache()["flex"]
	var key := _seat_key(surface_y)
	if flex.has(key):
		return flex[key]
	var was := _seat_phase
	var shown := h._inst.visible
	h._inst.visible = false
	_reference_floor(true)
	_quiet = true
	_seat_y = surface_y + over
	_seat_depth = 0.0
	var ax := JointAngles.axes(h.skeleton)
	var playback := h._tree.get("parameters/playback") as AnimationNodeStateMachinePlayback
	var seen := {"worst": -INF, "idle_s": 0.0}
	var gen := _sit_gen
	_seat_phase = "down"
	_seat_left_move = false
	h._play("%s_down" % _seat_set, false)
	var idle_s := (Human._sit_clips(_seat_set)["SitIdle"] as Animation).length
	# the clips end by themselves (`down` -> `idle` at the clip's end, `up` -> standing), each well under the cap
	var whole := await _each_step(4000, func() -> bool:
		var state := String(playback.get_current_node())
		var fading := state != "%s_down" % _seat_set or playback.get_current_play_position() < Human.SEAT_XFADE_S
		if not (_seat_phase == "down" and fading):
			for side: String in ["Left", "Right"]:
				seen["worst"] = maxf(seen["worst"], JointAngles.hip_flexion(h.skeleton, side, ax))
		if _seat_phase == "idle":
			seen["idle_s"] += MEASURE_STEP_S
			if seen["idle_s"] >= idle_s:
				_seat_phase = "up"
				h._play("%s_up" % _seat_set, false)
		return _seat_phase == "" or not _sitting)
	if not whole:
		return -INF
	var worst: float = seen["worst"]
	flex[key] = worst
	# standing again, as after [method _measure_seat_grounded]: the IK's carried residual cleared, the body back on its
	# standing offset, then seated again for the caller
	_quiet = false
	_seat_phase = "measure"
	h._inst.position = Vector3(0.0, -h._ground.sole_y if h._ground else 0.0, 0.0)
	if h._feet:
		h._feet.set_enabled(false)
	h._play(Human.MOVE_STATE, true)
	for i in 2:
		await h.get_tree().process_frame
		if _ended(gen):
			return -INF
	_reference_floor(false)
	_enter_seat()
	h._inst.visible = shown
	_seat_phase = was
	return worst


## Whether the body is seated (or sitting down or getting up).
func is_sitting() -> bool:
	# a measured body stands up between its hidden poses, for two frames: it was asked to sit all the same, and
	# whoever makes a seated body stand must not miss it there
	return _sitting or measuring


## Whether a transition is running (sitting down, getting up, or the first measurement of a set), so a caller does
## not start another.
func is_settling() -> bool:
	return measuring or _seat_phase in ["down", "up", "off", "measure", "fit"]


## Whether the body is drawn sitting down or getting up now.
func moving() -> bool:
	return _seat_phase in ["down", "up"]


## Where the seated body is in its clips: {phase: "down", "idle" or "up", at: seconds into that clip}; empty when no
## clip of the seat is drawn. A clip asked for that the state machine has not entered yet is at its start.
func clip_now() -> Dictionary:
	if h._tree == null or _seat_phase not in ["down", "idle", "up"]:
		return {}
	var playback := h._tree.get("parameters/playback") as AnimationNodeStateMachinePlayback
	if playback == null:
		return {}
	var state := String(playback.get_current_node())
	for phase: String in ["down", "idle", "up"]:
		if state == "%s_%s" % [_seat_set, phase]:
			return {"phase": phase, "at": playback.get_current_play_position()}
	return {"phase": _seat_phase, "at": 0.0}


## The seat set whose take sits nearest a hips height `hips_y` (world metres): each take's own seated hips height,
## scaled from its performer to this body by the two rest hips heights, the boundary their midpoint (SD-34f-2: no
## world or kind name decides it).
func _set_for_hips(hips_y: float) -> String:
	var body_h := h._rest_hips_y() * h.scale.y
	var best := "chair"
	var gap := INF
	for kind: String in Human.SIT_SETS:
		var d := Human.sit_data(kind)
		if d.is_empty():
			continue
		var take_hips := float(d["seated_hips_height_m"]) / float(d["rest_hips_height_m"]) * body_h
		if absf(take_hips - hips_y) < gap:
			gap = absf(take_hips - hips_y)
			best = kind
	return best


## The set for a seat surface `surface_y` high (SD-34f-2's rule, restored by coordinator decision 2, 2026-12-01, in
## place of D-s4-1's choice among the sets that reach): of the sets in order of their take's own seat height (the
## take's recorded seated hips height, [method take_order]), a higher one only at or above the midpoint of its and
## the next lower one's seat heights as measured on this body -- their reaches ([method seat_reach]), the height of the
## seat each take's seated pose sits on when its soles stand on the floor. So of the chair and stool sets, the stool
## set only at or above the two reaches' midpoint. Where the chosen set's reach is below the seat, the seat is `cut`
## for this body ([method seat_unreached], D-s4-1's fallback), and no pose rests its feet on that floor. The lowest take
## is then the one to draw: the higher one is a body half standing, with its feet down and its weight on them, so with
## nothing under the feet it hung over the stool with its thighs on the stool's front edge (#1169). Before the sets are measured
## on this body: by hips height alone ([method _set_for_hips]). No world, kind or body name decides it.
func set_for_surface(surface_y: float) -> String:
	_bind_seat_cache()
	var order := take_order()
	for kind: String in order:
		if float(_take_seat_m.get(kind, -1.0)) < 0.0:
			return _set_for_hips(surface_y + float(_seat_over.get("chair", 0.0)))
	var chosen: String = order[0]
	for i in range(1, order.size()):
		var mid := (float(_take_seat_m[order[i - 1]]) + float(_take_seat_m[order[i]])) * 0.5
		if surface_y >= mid:
			chosen = order[i]
	if float(_take_seat_m[chosen]) < surface_y:
		return order[0]
	return chosen


## The seat sets from the lowest take to the highest, by each take's recorded seated hips height (its sidecar's
## `seated_hips_height_m`): which set is the "higher" one is the takes' fact, not a body's measurement.
static func take_order() -> Array:
	var order: Array = Human.SIT_SETS.keys()
	order.sort_custom(func(a: String, b: String) -> bool:
		return float(Human.sit_data(a).get("seated_hips_height_m", 0.0)) < float(Human.sit_data(b).get("seated_hips_height_m", 0.0)))
	return order


## Measure, once per set on this body, the seated loop's hips height, hips-over-seat and reach, hidden, at the loop's
## first instant. The loop breathes, so a pose read after some frames depended on how long those frames took (#830:
## the stool's reach differed by up to 5 mm between frame rates). Selects the set. Returns the hips-over-seat (world
## metres), or -1.
func _measure_seat(kind: String) -> float:
	_seat_set = kind
	if not _seat_over.has(kind):
		var was := _seat_phase
		var gen := _sit_gen
		_seat_phase = "measure"
		var shown := h._inst.visible
		h._inst.visible = false
		# the take's own seated pose is measured, before any fit: no foot IK on it
		if h._feet:
			h._feet.set_enabled(false)
		h._play("%s_idle" % kind, true)
		# the tree writes the started loop's pose now, at 0 s, whatever the frame rate
		h._tree.advance(0.0)
		_seat_hips[kind] = h.skeleton.get_bone_global_pose(h.skeleton.find_bone("Hips")).origin.y
		_seat_over[kind] = SeatContact.hips_over_seat(h)
		_take_seat_m[kind] = _reach_now()
		# back to standing, so a transition starts from the standing state the body was drawn in: still hidden, and
		# with the IK still off, until the tree has written the standing pose again (two frames), so
		# neither the drawing nor the IK's carried residual keeps anything of the measured seated pose
		h._play(Human.MOVE_STATE, true)
		for i in 2:
			await h.get_tree().process_frame
			if _ended(gen):
				return -1.0
		if h._feet:
			h._feet.set_enabled(true)
		h._inst.visible = shown
		_seat_phase = was
	return _seat_over[kind]


## The body's reach in its current (seated, unfitted) pose ([method seat_reach]): its lowest seat vertex over its
## lowest sole, world metres; -1 where either cannot be measured. The whole thighs count here, not only the skin under the
## hips: half standing the thighs slope down in front of the hips, and a seat between the two heights would be inside them.
func _reach_now() -> float:
	var seat := SeatContact.lowest(h, SeatContact.AROUND_M)
	if h._ground == null or seat == INF:
		return -1.0
	var sole := h._ground.lowest()
	if sole == INF:
		return -1.0
	# the support points are in the floor node's frame (this node: upright, turned about the vertical only)
	return seat - (h.global_transform * Vector3(0.0, sole, 0.0)).y


## The standing corrections stood down: seated, the contact is the seat, not the floor, and the standing posture
## tucks arms and thighs in against the clip. The fit's third part (I-34f-7 (c)): with foot grounding on, the hips
## are no longer lifted to the floor, but `FootGrounding`'s IK (`DEP-144`) keeps the recorded planted feet on it
## after the pelvis has been moved to the seat; a body sitting is still, so both feet count as planted.
func _enter_seat() -> void:
	_sitting = true
	h.add_to_group(SeatedArms.GROUP)
	h.set_gait(0.0)  # nothing steps a seated body: a leg speed left over would wait for it to stand up
	if h._posture:
		h._posture.active = false
	_ground_feet(true)


## The seat fit's feet: `seated` stops the hips lift and keeps the IK on the planted feet; without foot grounding
## the floor contact simply stands down, as before S34-f.
func _ground_feet(seated: bool) -> void:
	if h._ground == null:
		return
	if h._feet == null:
		h._ground.active = not seated
		h._ground.lift_hips = true
		return
	h._ground.active = true
	h._ground.lift_hips = not seated
	h._feet.set_enabled(true)


## Standing again: the corrections back on, the soles on the floor, the body back on its node.
func _leave_seat() -> void:
	_sitting = false
	if h.is_in_group(SeatedArms.GROUP):
		h.remove_from_group(SeatedArms.GROUP)
	share = 0.0
	still_to_rise = 0.0
	_seat_phase = ""
	_seat_depth = 0.0
	if h._feet:
		h._feet.seat_share = 0.0
		h._feet.seat_advance_weight = 0.0
		h._feet.hanging = false
	if h._posture:
		h._posture.resume()
	_ground_feet(false)
	if h._ground:
		h._ground.active = true
	if h._inst != null:
		h._inst.position = Vector3(0.0, -h._ground.sole_y if h._ground else 0.0, 0.0)


## The hips-over-seat as drawn on a surface `surface_y` high, with the feet grounded (fit (a) measured with fit (c)
## applied; S34-f §15, 2026-11-30). The take's own measurement (`over`, IK off) holds where the recorded feet reach
## the floor; where the seat is lower than the recorded shins (a long-legged body on a 0.45 m chair), `DEP-144`'s IK
## lifts the feet and the thighs with them, and the seat vertex rises off the seat (G-13 measured +22..+33 mm). So
## the seated loop is drawn hidden on this surface with the IK on, and the pelvis is lowered until the drawn seat
## vertex is on the surface (at most four rounds, until a round moves it less than 2 mm, a tenth of G-13's bound).
## Cached per set and surface height (mm) on the body: the first sit on a new height hides the body for up to about a
## second while it is measured (as the set's own measurement already hides it for a few frames). Measured on the
## reference floor ([method _reference_floor]): the seat gate's number wherever the body stands.
func _measure_seat_grounded(surface_y: float, over: float) -> float:
	var key := _seat_key(surface_y)
	if _seat_grounded.has(key):
		return _seat_grounded[key]
	var was := _seat_phase
	var gen := _sit_gen
	var shown := h._inst.visible
	h._inst.visible = false
	_reference_floor(true)
	_seat_phase = "fit"
	_seat_depth = 0.0
	h._play("%s_idle" % _seat_set, true)
	var hi := h.skeleton.find_bone("Hips")
	for i in 4:
		_seat_y = surface_y + over
		_fit_seat()
		# the drawn hips-over-seat once the tree, the pelvis offset and the IK have settled: unchanged (0.5 mm) over
		# two steps running, after at least ten steps (the tree's two, the IK's ramp) and at most forty
		var seen := {"drawn": INF, "calm": 0, "steps": 0}
		var whole := await _each_step(40, func() -> bool:
			var hips := (h.skeleton.global_transform * h.skeleton.get_bone_global_pose(hi)).origin.y
			var now := hips - SeatContact.lowest(h)
			seen["calm"] = int(seen["calm"]) + 1 if absf(now - float(seen["drawn"])) < 0.0005 else 0
			seen["drawn"] = now
			seen["steps"] = int(seen["steps"]) + 1
			return int(seen["steps"]) >= 10 and int(seen["calm"]) >= 2)
		if not whole:
			return -1.0
		var drawn: float = seen["drawn"]
		if not is_finite(drawn) or drawn <= 0.0:
			break
		# both world metres, as `over` is (`SeatContact.hips_over_seat`)
		var step := drawn - over
		over = drawn
		if absf(step) < 0.002:
			break
	_seat_grounded[key] = over
	# back to standing as in [method _measure_seat]: the IK off (its carried residual cleared) until the tree has
	# written the standing pose again, and the body back on its standing offset ("measure": the fit stays out, so the
	# first frame of the transition does not start from the seated offset)
	_seat_phase = "measure"
	h._inst.position = Vector3(0.0, -h._ground.sole_y if h._ground else 0.0, 0.0)
	h._feet.set_enabled(false)
	h._play(Human.MOVE_STATE, true)
	for i in 2:
		await h.get_tree().process_frame
		if _ended(gen):
			return -1.0
	_reference_floor(false)
	h._feet.set_enabled(true)
	h._inst.visible = shown
	_seat_phase = was
	return over


## The fit of the playing seat clip, every frame (I-34f-7): (1) height: the pelvis offset blends from the standing
## offset (soles on the floor) to the seated one (the body's seat vertex on the surface) in step with the clip's own
## hips, between the rest hips height and the seated loop's; (2) depth: the take's own horizontal path (sidecar, in
## rest hips heights; the import normalised the hips the same way), its forward part scaled so the transition starts
## or ends `_seat_depth` in front of the node. And the phase advances when the state machine has left the clip.
func _fit_seat() -> void:
	if h._inst == null or h.skeleton == null or h._tree == null or _seat_phase in ["", "measure"]:
		share = 0.0
		still_to_rise = 0.0
		if h._feet:
			h._feet.seat_share = 0.0
			h._feet.seat_advance_weight = 0.0
		return
	var playback := h._tree.get("parameters/playback") as AnimationNodeStateMachinePlayback
	var state := String(playback.get_current_node())
	if _seat_phase == "down" and state == "%s_idle" % _seat_set and _seat_left_move:
		_seat_phase = "idle"
		if not _quiet:
			h.seat_settled.emit("down", Vector3.ZERO)
	elif _seat_phase == "up" and state == Human.MOVE_STATE:
		var offset := h.global_transform.basis * Vector3(h._inst.position.x, 0.0, h._inst.position.z)
		_leave_seat()
		if not _quiet:
			h.seat_settled.emit("up", offset)
		return
	elif _seat_phase == "off" and state == Human.MOVE_STATE and String(playback.get_fading_from_node()) == "":
		_leave_seat()
		if _tells_off:
			h.seat_settled.emit("up", Vector3.ZERO)
		return
	if state == "%s_down" % _seat_set:
		_seat_left_move = true
	# the transition whose clip is drawn: a stand asked for while the body goes down leaves the machine in the sitting-down
	# clip to its end, and the getting-up path put the body into the seat by up to 47 cm in one frame (#1121)
	var plays := "down" if _seat_phase == "up" and state == "%s_down" % _seat_set else _seat_phase
	var hi := h.skeleton.find_bone("Hips")
	var h_rest := h._rest_hips_y()
	var h_seat: float = _seat_hips.get(_seat_set, h_rest)
	var h_now := h.skeleton.get_bone_global_pose(hi).origin.y
	var blend := 1.0
	# while the machine still cross-fades into the seated loop from standing (a seat taken in one frame, [method sit_on])
	# the height follows the drawn hips as in the transitions (I-34f-7 (a))
	# (`state`: the machine has not left standing yet, for one frame; at the seat's height it would stand on the seat)
	var fading_in := _seat_phase == "idle" \
		and Human.MOVE_STATE in [state, String(playback.get_fading_from_node())]
	if (_seat_phase in ["down", "up", "off"] or fading_in) and h_rest - h_seat > 1e-4:
		blend = clampf((h_rest - h_now) / (h_rest - h_seat), 0.0, 1.0)
	share = blend
	var y_stand := _stood_on + (-h._ground.sole_y if h._ground else 0.0)
	# the grounded hips-over-seat holds only while the IK stands the feet on a drawn floor; else the take's own
	if _seat_phase in ["down", "idle", "up", "off"] and _seat_over_take > 0.0 and _seat_over_ik > 0.0:
		var on := h.feet_on_floor()
		if on != _seat_ik_on:
			_seat_ik_on = on
			_seat_y = _seat_surface + (_seat_over_ik if on else _seat_over_take)
	var y_seat := _seat_y / maxf(h.scale.y, 0.01) - h_seat
	var pos := Vector3(0.0, lerpf(y_stand, y_seat, blend), 0.0)
	# fit 4 (I-34f-7 (d)): while a seat clip plays the foot grounding steps a raised planted foot forward along the floor
	# (`FootGrounding.seat_advance`), entering over the engine's own cross-fade into `SitDown` and leaving over the
	# same time at the end of `StandUp` (`SEAT_XFADE_S`), so the step is never taken in one frame (D-s6 fix (3)). The
	# engine starts the at-end transition out of `StandUp` `SEAT_XFADE_S` before the clip ends, so the step fades out
	# over the `SEAT_XFADE_S` before that: it is 0 when the machine enters `move` (coordinator decision 1, 2026-12-01)
	if h._feet:
		h._feet.seat_share = blend
		var w := 1.0
		if plays == "down":
			w = clampf(playback.get_current_play_position() / Human.SEAT_XFADE_S, 0.0, 1.0) \
				if state == "%s_down" % _seat_set else 0.0
		elif plays == "up" and state == "%s_up" % _seat_set:
			var left := playback.get_current_length() - playback.get_current_play_position()
			w = clampf((left - Human.SEAT_XFADE_S) / Human.SEAT_XFADE_S, 0.0, 1.0)
		h._feet.seat_advance_weight = w
		# not where the legs do not reach the floor (D-s4-1, a `cut`): lowering the feet onto it there would pull the
		# legs, and the pelvis with them, into the seat. They hang as they stand on an ordinary chair (#1169)
		var hangs := seat_unreached(_seat_surface)
		h._feet.seat_feet_on_floor = bool(Human.SIT_FEET_ON_FLOOR.get(_seat_set, false)) and not hangs
		h._feet.hanging = hangs
		h._feet.hang_y = blend * maxf(_seat_surface - CHAIR_SEAT_M, 0.0) / maxf(h.scale.y, 0.01)
	if plays in ["down", "up"] and _seat_depth > 0.0:
		var clip := "SitDown" if plays == "down" else "StandUp"
		var path: Array = Human.sit_data(_seat_set).get("actions", {}).get(clip, {}).get("hips_path", [])
		if path.size() >= 2:
			# the clip's own time: until the machine has entered the clip, its position is the standing or the seated
			# loop's, and the body was drawn standing in the chair for one frame (#1121)
			var in_clip := state == "%s_%s" % [_seat_set, plays]
			var here := _path_at(path, playback.get_current_play_position() if in_clip else 0.0)
			var end: Array = path[0] if plays == "down" else path[path.size() - 1]
			var far := -float(end[2]) * h_rest   # the take's own forward distance at the far end, h.skeleton units
			var k := _seat_depth / far if far > 1e-3 else 0.0
			# the stool's take begins 66 mm beside the seat: the body goes there over the cross-fade, as its pose does
			var entered := 1.0
			if plays == "down":
				entered = clampf(playback.get_current_play_position() / Human.SEAT_XFADE_S, 0.0, 1.0) if in_clip else 0.0
			pos.x = here.x * h_rest * entered
			pos.z = -here.y * h_rest * k
	h._inst.position = pos
	still_to_rise = (y_seat - pos.y) * h.scale.y


## The height of a held first-person eye: from `standing` to the drawn `head` by [member share], and back.
## The body is raised onto the seat on the way, so a head taken as drawn is low twice: on a stool the eye sank 4 cm below
## its seated height and came back up (#981). What is still to be raised is added, by the share again: added whole, it
## lifts a head that is still standing, and the eye rose up to 2.3 cm above its standing height.
func held_eye(standing: float, head: float) -> float:
	return lerpf(standing, head + still_to_rise * share, share)


## The sidecar path at `t` seconds, linearly between its samples: (lateral, Blender-forward) in rest hips heights.
static func _path_at(path: Array, t: float) -> Vector2:
	var i := 0
	while i < path.size() - 2 and float(path[i + 1][0]) < t:
		i += 1
	var a: Array = path[i]
	var b: Array = path[i + 1]
	var span := maxf(float(b[0]) - float(a[0]), 1e-6)
	var w := clampf((t - float(a[0])) / span, 0.0, 1.0)
	return Vector2(lerpf(a[1], b[1], w), lerpf(a[2], b[2], w))


## The hips can only be measured once the tree has actually written the seated
## pose. A single deferred call is too early -- it measures the standing pose
## and places the body half a metre out, which is what the first version did.
func _settle_seat() -> void:
	await h.get_tree().process_frame
	await h.get_tree().process_frame
	_seat_hips[_seat_set] = h.skeleton.get_bone_global_pose(h.skeleton.find_bone("Hips")).origin.y
	_place_on_seat()


## Put the hips on the seat the caller says the person is sitting on.
##
## The first version solved for the feet instead -- drop the body until they
## reach y = 0 -- and let the hips land wherever the pose put them, about
## 0.39 m, which is below every chair in the scene. A seated person's contact
## with the world is the seat, not the floor.
func _place_on_seat() -> void:
	var hi := h.skeleton.find_bone("Hips")
	if hi < 0 or h._inst == null:
		return
	var hips_y := h.skeleton.get_bone_global_pose(hi).origin.y * h.scale.y
	h._inst.position.y = (_seat_y - hips_y) / maxf(h.scale.y, 0.01)
	# Report the foot clearance, so a seat height that does not suit the pose
	# shows up in the log rather than only in a screenshot from one angle.
	var lowest := INF
	for bone in ["LeftFoot", "RightFoot"]:
		var i := h.skeleton.find_bone(bone)
		if i >= 0:
			lowest = minf(lowest, h.skeleton.get_bone_global_pose(i).origin.y)
	if lowest < INF:
		var foot: float = (lowest + h._inst.position.y) * h.scale.y
		if absf(foot) > 0.10:
			push_warning("human.gd: seated on a %.2f m seat leaves the feet %+.2f m off the floor"
				% [_seat_y, foot])
