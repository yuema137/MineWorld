## `--slice-sit-play` (PR S34-f C5, AC-34f-2 and AC-34f-3): the player sits and stands in the real 3D client against
## a real server, by the keys a player presses. World-agnostic: the points are given, the probe finds them in what the
## world discloses and walks by the world's own route.
##
##   --sit-taken=<point>   a seat another person sits on: E there shows the server's refusal and sends nothing else
##   --sit-near=<point>    a free seat within reach: E sits; drawn seated only after the world says so; the first-person
##                         eye at the head bone; a movement key stands the player up, the body moving nothing before
##                         the world says it stands
##                         and the eye never leaves the way from standing to seated meanwhile, nor back where the
##                         recorded clip plays (#903); more than one point, separated by commas: one after the other
##   --sit-late=1          first wait for the look's hidden copy: the near case's sits then measure nothing
##   --sit-early=<point>   a sit left again while the body is still measured on the seat: twice, once as the measuring
##                         starts and once in its hidden clips; the player walks at once, and then sits as in the near
##                         case. Then E to sit, E to stand while it is measured, at several instants, and E to sit again:
##                         the body ends up seated, drawn and animated, and the player can leave
##   --sit-fps=<n>         draw at most n frames a second
##   --sit-far=<point>     a seat out of the offer's reach: E walks there by the world's walk and sits; E stands
##
## The near case also prints `SIT-RECORD {token, request}` for each request its E press sent, as it went out (the
## 3D half of AC-S34-8). Each case prints `SIT-PLAY {...}` with what it measured and `PASS <case>` or
## `FAIL <case>: <why>`; then
## `sit play: PASS` or `sit play: FAIL`. Nothing here decides anything the server decides (I-34f-1).
class_name SliceProbeSit
extends SliceProbeWorld

const SIT_MODES := ["sit-play"]
## Wall seconds a case waits for the world (a sit, a stand, a walk to a far seat at one stride per second).
const CASE_WAIT := 40.0
## How far in front of a seat's point the player stands to aim at it, in person radii (`Player.CAPSULE_RADIUS`): one
## body's width, room to see the seat below the reticle. A place to stand, not a rule: the server says whether the
## seat is near enough (the first run stood two widths off and the server answered `too_far_away`, so the chain
## walked first; the taken case then sent more than its one `sit`).
const STAND_OFF := 2.0
## The longest a sit whose look is measured may take until the body goes down, in seconds of drawn time (the clock the
## clips run on, so a slow machine has as many): 0.75 s was measured on a bench.
const LATE_START_S := 1.5
## The longest a look's hidden copy may take to measure every seat height of a world, in the same seconds: some 23 s in
## Social Cafe.
const COPY_WAIT_S := 90.0
## When the second E comes, seconds after the player is seated: in the sets' poses, the grounded seat, and the clips.
const AGAIN_S := [0.1, 0.3, 1.5, 4.0]
## What the eye may do on its way from standing to seated ([method _eye_path]): leave it by, or rise again by, EYE_OFF_M
## (a person leans 3 cm forward and down before rising, a seated body breathes over 1.5 cm); and move faster than
## EYE_M_S, twice what the recorded clip does, by no more than EYE_OFF_M either. On a seat taken in one frame (`CUT`) no
## clip plays: there it may cover the way at twice the even speed of the cross-fade (`Human.SEAT_XFADE_S`).
const EYE_OFF_M := 0.04
const EYE_M_S := 1.0

var _fails := 0
var _said: Array = []
## Every request this run sent, in order: its action type, and its token and whole frame at the same index.
var _sent: Array = []
var _tokens: Array = []
var _requests: Array = []


static func requested() -> bool:
	return requested_of(SIT_MODES) != ""


func _modes() -> Array:
	return SIT_MODES


func _run(mode: String) -> void:
	match mode:
		"sit-play": await _sit_play()
		_: await super(mode)


static func _sit_arg(name: String) -> String:
	for a in OS.get_cmdline_user_args():
		if a.begins_with("--%s=" % name):
			return a.substr(name.length() + 3)
	return ""


func _sit_play() -> void:
	print("== S34-f C5 -- the player sits and stands ==\n")
	var link := slice.link
	if link == null:
		print("FAIL: no --server= given\n\nsit play: FAIL")
		_exit_code = 1
		return
	var waited := 0.0
	while waited < 20.0 and (not link.client.is_seated() or link.here == "" or link._reconcile):
		await get_tree().process_frame
		waited += get_process_delta_time()
	link.said.connect(func(key: String, args: Dictionary, _notice: bool) -> void:
		_said.append(MineWorldText.text(key, args)))
	link.client.submitted_request.connect(func(token: String, request: Dictionary) -> void:
		_sent.append(String(request.get("action_type", "")))
		_tokens.append(token)
		_requests.append(request.duplicate(true)))
	player.set_camera(CameraRig.Mode.FIRST_PERSON)
	Engine.max_fps = int(_sit_arg("sit-fps"))
	await _hold(0.5)
	print("SIT-PLAY %s" % JSON.stringify({"observer": link.client.observer, "place": link.here}))
	if _sit_arg("sit-taken") != "":
		await _case_taken(link, _sit_arg("sit-taken"))
	var late := _sit_arg("sit-late") != ""
	if late:
		await _copy_done(link)
	for point in _sit_arg("sit-near").split(",", false):
		await _case_near(link, point, late)
	if _sit_arg("sit-early") != "":
		await _case_early(link, _sit_arg("sit-early"))
	if _sit_arg("sit-far") != "":
		await _case_far(link, _sit_arg("sit-far"))
	print("\nsit play: %s" % ("PASS" if _fails == 0 else "FAIL"))
	_exit_code = 0 if _fails == 0 else 1
	link.client.disconnect_from_world("probe done")
	await _hold(0.2)


func _sit_check(ok: bool, case: String, why: String) -> bool:
	if not ok:
		_fails += 1
		print("FAIL %s: %s" % [case, why])
	return ok


## The disclosed pose of `point` in the player's place: pelvis and point in the scene, the seat's height, or {}.
func _seat(link: SliceLink, point: String) -> Dictionary:
	var obs := link.client.latest
	var pose := link.seating.pose_of(MineWorldSitRule.tags_of(obs), MineWorldSitRule.disclosed_of(obs), point)
	if pose.is_empty():
		return {}
	var at: Vector2 = pose["at"]
	var pelvis: Vector2 = pose["pelvis"]
	var away := (at - pelvis).normalized() if (at - pelvis).length() > 1.0 else Vector2.ZERO
	return {"pelvis": link.on_drawn_ground(link.to_scene(link.here, {"x": pelvis.x, "y": pelvis.y})),
		"at": link.on_drawn_ground(link.to_scene(link.here, {"x": at.x, "y": at.y})),
		"approach": {"x": at.x + away.x * STAND_OFF * Player.CAPSULE_RADIUS * 1000.0,
			"y": at.y + away.y * STAND_OFF * Player.CAPSULE_RADIUS * 1000.0},
		"height": float(pose["seat_height_m"])}


## Walk to stand in front of `point` and aim at its pick volume, at the seat's point (in front of the pelvis, so a
## person sitting there does not take the ray first). Returns the aim, as the link reads it.
func _face_seat(link: SliceLink, seat: Dictionary) -> Dictionary:
	await _route_to(link, seat["approach"], 20.0)
	await _hold(0.5)
	await _aim_at((seat["at"] as Vector3) + Vector3.UP * float(seat["height"]) * 0.5)
	await _hold(0.2)
	return link.aim()


func _press_e() -> void:
	var press := InputEventKey.new()
	press.physical_keycode = KEY_E
	press.pressed = true
	Input.parse_input_event(press)
	await get_tree().process_frame
	var release := InputEventKey.new()
	release.physical_keycode = KEY_E
	release.pressed = false
	Input.parse_input_event(release)


## The observer's own disclosed seat in the latest observation, or "".
static func _disclosed_seat(link: SliceLink) -> String:
	var p: Variant = link.client.latest.component_value(link.client.observer, MineWorldSitChain.POSTURE)
	if typeof(p) == TYPE_DICTIONARY and typeof(p.get("seated")) == TYPE_DICTIONARY:
		return String(p["seated"].get("point", ""))
	return ""


func _case_taken(link: SliceLink, point: String) -> void:
	var case := "taken %s" % point
	var seat := _seat(link, point)
	if not _sit_check(not seat.is_empty(), case, "the point is not disclosed and depicted here"):
		return
	var aim := await _face_seat(link, seat)
	if not _sit_check(aim.get("sit_point", "") == point, case, "the reticle meets %s, not the seat" % [aim]):
		return
	var sent_before := _sent.size()
	var said_before := _said.size()
	await _press_e()
	var t := 0.0
	var answer := {}
	# every frame from the press: the body is never drawn seated here (I-34f-2; X-34f-3)
	var drawn := false
	while t < 11.0:
		await get_tree().process_frame
		t += get_process_delta_time()
		drawn = drawn or link.player_seat.seated_point != ""
		# the answer to the `sit` this E sent (not to a walk the chain may have sent before it)
		var asked := _sit_token(sent_before)
		for a in link.answers:
			if asked != "" and a.get("token", "") == asked:
				answer = a
		if not answer.is_empty() and t >= 1.0:
			break
	var sent := _sent.slice(sent_before)
	var hud := _said.slice(said_before)
	print("SIT-PLAY %s" % JSON.stringify({"case": "taken", "point": point, "sent": sent, "answer": answer.get("result", ""),
		"detail": answer.get("detail", {}), "hud": hud, "seated": link.player_seat.seated_point}))
	if _sit_check(answer.get("result", "") == "rejected", case, "the server's answer was %s" % [answer]) \
			and _sit_check(sent == [SliceIntents.SIT], case, "sent %s, not one sit" % [sent]) \
			and _sit_check(not drawn, case, "drawn SEATED on a seat the world refused") \
			and _sit_check(not hud.is_empty(), case, "nothing said in the HUD"):
		print("REFUSED %s %s" % [point, SliceThings.code_of((answer["detail"] as Dictionary).get("rejected"))])
		print("PASS %s" % case)


## The token of the first `sit` sent since request `from`, or "".
func _sit_token(from: int) -> String:
	for i in range(from, _sent.size()):
		if _sent[i] == SliceIntents.SIT:
			return String(_tokens[i])
	return ""


## Sits by E on `point` and waits until the body is drawn seated; returns whether it was, checking that it was drawn
## seated only once the world disclosed the seat (X-34f-3).
func _sit_by_e(link: SliceLink, case: String, point: String, wait: float) -> bool:
	await _press_e()
	var t := 0.0
	while t < wait and link.player_seat.seated_point != point:
		await get_tree().process_frame
		t += get_process_delta_time()
	if not _sit_check(link.player_seat.seated_point == point, case, "never drawn seated at %s (%s)" % [point,
			link.player_seat.log]):
		return false
	# drawn seated in the frame the observation came: it must disclose the observer seated there
	if not _sit_check(_disclosed_seat(link) == point, case, "drawn SEATED before the world disclosed the seat"):
		return false
	t = 0.0
	while t < 10.0 and not (link.player_seat.log.has("SAT %s" % point) or link.player_seat.log.has("SEATED %s CUT" % point)):
		await _hold(0.1)
		t += 0.1
	return _sit_check(link.player_seat.log.has("SAT %s" % point) or link.player_seat.log.has("SEATED %s CUT" % point),
		case, "the sitting-down never ended (%s)" % [link.player_seat.log])


## What the view may do between two frames of a sit ([method _view_path], #930): turn as a person turns
## (`Player.TURN_DEG_PER_S`) and go along the ground at twice a walk, each with one physics tick more than the
## frame lasted. A seat taken in one frame is reached within its cross-fade.
const VIEW_M_S := 2.0 * Player.WALK_SPEED

## How far from the sit point the body may be as it is let go: it is put exactly there.
const STOOD_OFF_M := 0.01

## The first-person camera in each frame of the near case's sit: [seconds, yaw in degrees, x, z]. The seconds are the
## engine's, added up: the ticks that moved the body since the last look, or the longer of the two frames that moved the
## view (see `_eyes`), whichever is more. By the clock a step of the right speed can read as a jump on an uneven machine (#1023).
var _views: Array[Vector4] = []
var _ticks := 0
## The first-person eye as drawn in each frame of the near case's sit: [milliseconds, metres above the player, seconds the
## engine gave the frame that moved most of it]. That is the engine's time for the frame before the last one, not the time
## since the last look. What `process_frame` sees was drawn in the last frame, but there `HumanSeat._fit_seat` runs before
## the animation: the body's height and `share` follow the pose of the frame before, two readings back (#1035). Only the
## `Head` bone, about a quarter of the eye's way, follows the last frame. That quarter is not in the time given here and
## has to fit in EYE_OFF_M: at most 2.5 cm in 1 634 frames recorded on a hosted Mac. On an uneven machine these times
## differ by 0.1 s, and against the wrong one a step of the clip's own speed read as a jump (#1023).
var _eyes: Array[Vector3] = []
## The engine's time for the last frame (x) and for the one before it (y).
var _frames_s := Vector2.ZERO
## Meanwhile, from when the body has reached the seat: the frames in which the body was measured, and the seconds until it had
## visibly begun to go down (-1: not yet).
var _measured_frames := 0
var _held_s := 0.0
var _down_after_s := -1.0


func _watch_eye() -> void:
	var ticks := Engine.get_physics_frames()
	var gone := 0.0
	if not _views.is_empty():
		gone = maxf(float(ticks - _ticks) / Engine.physics_ticks_per_second, maxf(_frames_s.x, _frames_s.y))
	_ticks = ticks
	var camera := player.rig.first_person
	_views.append(Vector4((_views[-1].x if not _views.is_empty() else 0.0) + gone, rad_to_deg(player.global_rotation.y),
		camera.global_position.x, camera.global_position.z))
	_eyes.append(Vector3(Time.get_ticks_msec(), camera.global_position.y - player.global_position.y, _frames_s.y))
	_frames_s = Vector2(get_process_delta_time(), _frames_s.x)
	if slice.link.player_seat.phase != "seated":
		return
	var seat: HumanSeat = player.body.body.seat
	_measured_frames += int(seat.measuring)
	_held_s += get_process_delta_time()
	if _down_after_s < 0.0 and seat.share > 0.05:
		_down_after_s = _held_s


func _watch(on: bool) -> void:
	if on:
		_eyes.clear()
		_views.clear()
		_frames_s = Vector2.ZERO
		_measured_frames = 0
		_held_s = 0.0
		_down_after_s = -1.0
		get_tree().process_frame.connect(_watch_eye)
	elif get_tree().process_frame.is_connected(_watch_eye):
		get_tree().process_frame.disconnect(_watch_eye)


## Whether the view never jumped on the way to the seat, along the ground or in its direction (#930).
func _view_path(case: String, seat: Dictionary, cut: bool) -> void:
	var speed := VIEW_M_S
	if cut:
		speed = maxf(speed, 2.0 * (seat["pelvis"] as Vector3).distance_to(seat["at"]) / Human.SEAT_XFADE_S)
	var turned := 0.0
	var gone := 0.0
	var last := _views[0]
	for v in _views:
		var secs := v.x - last.x + 1.0 / Engine.physics_ticks_per_second
		var turn := absf(rad_to_deg(angle_difference(deg_to_rad(last.y), deg_to_rad(v.y))))
		var step := Vector2(v.z - last.z, v.w - last.w).length()
		turned += turn
		gone += step
		if not _sit_check(turn <= Player.TURN_DEG_PER_S * secs + 0.1 and step <= speed * secs + 0.001, case,
				"the view jumped %.2f s after E: %.1f deg and %.3f m in %.3f s" % [v.x, turn, step, v.x - last.x]):
			return
		last = v
	print("VIEW-PATH %s: %d frames, turned %.0f deg, went %.2f m" % [case, _views.size(), turned, gone])


## Whether the eye went from `standing` to `seated` without leaving the way there, turning back on it or jumping.
func _eye_path(case: String, standing: float, seated: float, cut: bool) -> void:
	var speed := EYE_M_S
	if cut:
		speed = maxf(speed, 2.0 * absf(seated - standing) / Human.SEAT_XFADE_S)
	var way := signf(seated - standing)
	var far := standing
	var last := _eyes[0]
	for e in _eyes:
		var why := ""
		if e.y < minf(standing, seated) - EYE_OFF_M or e.y > maxf(standing, seated) + EYE_OFF_M:
			why = "is off the way"
		elif way * (e.y - far) < -EYE_OFF_M:
			why = "turned back from %.3f m on the way" % far
		elif absf(e.y - last.y) > EYE_OFF_M + speed * e.z:
			why = "jumped from %.3f m in a frame of %d ms on the way" % [last.y, roundi(e.z * 1000.0)]
		if not _sit_check(why == "", case, "the eye at %.3f m, %d ms after E, %s from %.3f m to %.3f m" % [e.y,
				e.x - _eyes[0].x, why, standing, seated]):
			return
		far = way * maxf(way * far, way * e.y)
		last = e
	print("EYE-PATH %s: %d frames in %d ms, %.3f to %.3f m" % [case, _eyes.size(), last.x - _eyes[0].x, standing, seated])


## The first-person eye and the body seated: the eye at the `Head` bone, below the standing eye.
##
## Read once the body has been measured on the seat and its pose has settled. The first sit of a look measures the body
## in poses of its own, hidden, over many frames, and the held eye follows them: up to 1.774 m on `window-stools.1`,
## where the settled eye is 1.64 m. A read after a fixed 0.3 s fell among them on a slow runner.
func _seated_view(case: String, standing_eye: float) -> Dictionary:
	var human: Human = player.body.body
	var seat: HumanSeat = human.seat
	var t := 0.0
	# `_quiet`: a hidden measurement plays the seated loop too, and is not settling meanwhile
	while t < CASE_WAIT and (not seat.is_sitting() or seat.is_settling() or seat._quiet):
		await get_tree().process_frame
		t += get_process_delta_time()
	if _sit_check(t < CASE_WAIT, case, "the body never settled on the seat (phase '%s')" % seat._seat_phase):
		await seat.seat_settled_pose()
	# the bone is read from the skeleton itself, as its update ends (its modifiers' pose is gone later in the frame):
	# `Player.head_height` is where the eye gets its height, so it could not show the eye to be wrong
	await human.skeleton.skeleton_updated
	var eye := player.rig.first_person.global_position.y - player.global_position.y
	var head := (human.skeleton.global_transform \
		* human.skeleton.get_bone_global_pose(human.skeleton.find_bone("Head"))).origin.y - player.global_position.y
	var out := {"eye_standing": standing_eye, "eye_seated": eye, "head": head, "sitting": human.is_sitting(),
		"set": human.seat_set()}
	_sit_check(human.is_sitting(), case, "the player's body is not drawn seated")
	_sit_check(absf(eye - head) < 0.001 and eye < standing_eye, case, "the eye %.3f m is not at the head bone %.3f m below the standing eye %.3f m (phase '%s', set %s, seat fit %.3f m, waited %.1f s)"
		% [eye, head, standing_eye, seat._seat_phase, human.seat_set(), seat._seat_y, t])
	return out


## Waits until the player has got up. One that sat must then be at the seat's sit point in that same moment: the
## observation that puts the body there may come later, and until then the player sees it where the seat left it.
func _wait_stood(link: SliceLink, case: String) -> bool:
	var human: Human = player.body.body
	var off := {}
	# connected after the seat's own handler, so it reads the body right after that has let it go
	var read := func(which: String, _offset: Vector3) -> void:
		if which == "up" and not link.player_seat.holds():
			var gap: Vector3 = player.global_position - link.player_seat._seat["point"]
			off["m"] = Vector2(gap.x, gap.z).length()
			_print_placed(link, case)
	human.seat_settled.connect(read)
	var t := 0.0
	while t < CASE_WAIT and link.player_seat.holds():
		await get_tree().process_frame
		t += get_process_delta_time()
	human.seat_settled.disconnect(read)
	var rose := link.player_seat.log.has("STAND_UP")
	return _sit_check(not link.player_seat.holds() and link.player_seat.log.has("STOOD"), case, "never stood (%s)" % [
			link.player_seat.log]) \
		and _sit_check(not rose or float(off.get("m", INF)) < STOOD_OFF_M, case,
			"got up %.2f m from the sit point" % float(off.get("m", INF)))


## Prints how long after getting up the next observation placed the body.
func _print_placed(link: SliceLink, case: String) -> void:
	var from := Time.get_ticks_msec()
	while not link.is_placed() and Time.get_ticks_msec() - from < CASE_WAIT * 1000.0:
		await get_tree().process_frame
	print("STOOD-PLACED %s: %d ms" % [case, Time.get_ticks_msec() - from])


## Waits until the hidden copy has measured the player's look on every seat height of the world.
func _copy_done(link: SliceLink) -> void:
	var seat: HumanSeat = player.body.body.seat
	var heights: Array = link._figures.seat_heights
	var t := 0.0
	while t < COPY_WAIT_S and not (seat.seats_measured(heights) and int(seat._bind_seat_cache()["busy"]) == 0):
		await get_tree().process_frame
		t += get_process_delta_time()
	print("COPY done after %.1f s" % t)
	_sit_check(t < COPY_WAIT_S, "late", "no hidden copy measured the player's look within %.0f s of joining" % COPY_WAIT_S)


## On the way to the seat the view stays the player's (#930): once they look round, only they turn it, while the body goes
## on turning to the seat; and seated, they look round without turning the body on its seat.
func _case_round(link: SliceLink, point: String) -> void:
	var case := "look round %s" % point
	await _face_seat(link, _seat(link, point))
	link.player_seat.log.clear()
	if not await _on_the_way(link, case, point):
		return
	player.look(Vector2(120.0, 0.0))
	var view := player.rotation.y
	var forced := 0.0
	var t := 0.0
	while t < CASE_WAIT and link.player_seat.phase == "approach":
		await get_tree().process_frame
		t += get_process_delta_time()
		forced = maxf(forced, absf(angle_difference(view, player.rotation.y)))
	var body := player.body.global_rotation.y
	player.look(Vector2(300.0, 0.0))
	await _hold(0.2)
	var spun := absf(angle_difference(body, player.body.global_rotation.y))
	var off := absf(angle_difference(body, float(link.player_seat._seat["yaw"]) + PI))
	print("LOOK-ROUND %s: the view was turned %.2f deg, the seated body %.2f deg, it is %.2f deg off its seat" % [point,
		rad_to_deg(forced), rad_to_deg(spun), rad_to_deg(off)])
	if _sit_check(link.player_seat.phase == "seated", case, "never sat down") \
			and _sit_check(forced < 0.001, case, "the view turned %.1f deg against the player" % rad_to_deg(forced)) \
			and _sit_check(spun < 0.001 and off < 0.001, case, "looking round turned the body on its seat"):
		print("PASS %s" % case)
	await _press_e()
	await _wait_stood(link, case)


## A movement key on the way to the seat: the player never sits, and walks on from where they are, with no jump (#930).
func _case_cancel(link: SliceLink, point: String) -> void:
	var case := "cancel %s" % point
	var seat := _seat(link, point)
	await _face_seat(link, seat)
	link.player_seat.log.clear()
	_watch(true)
	if not await _on_the_way(link, case, point):
		_watch(false)
		return
	await _hold(0.2)
	Input.action_press("move_back")
	var stood := await _wait_stood(link, case)
	var from := player.global_position
	await _hold(1.0)
	Input.action_release("move_back")
	await _hold(0.5)
	_watch(false)
	_view_path(case, seat, false)
	var sat := link.player_seat.log.has("SEATED %s" % point) or link.player_seat.log.has("SEATED %s CUT" % point)
	var gone := from.distance_to(player.global_position)
	print("CANCEL %s: walked %.2f m from where the key was pressed" % [point, gone])
	if stood and _sit_check(not sat, case, "the player sat down") \
			and _sit_check(gone > 0.2, case, "the player walked only %.2f m" % gone):
		print("PASS %s" % case)


## E on the seat, until the body is on its way there.
func _on_the_way(link: SliceLink, case: String, point: String) -> bool:
	await _press_e()
	var t := 0.0
	while t < CASE_WAIT and not (link.player_seat.seated_point == point and link.player_seat.phase == "approach"):
		await get_tree().process_frame
		t += get_process_delta_time()
	return _sit_check(t < CASE_WAIT, case, "never went to the seat (%s)" % [link.player_seat.log])


## The player changes their mind while the body is still being measured on the seat: the player stands and walks, the
## body is shown, and no half-made measurement is kept; then a first sit as in the near case. Every measurement is
## forgotten first, once the hidden copy is done, so that the player's own body is the only one measuring.
func _case_early(link: SliceLink, point: String) -> void:
	var human: Human = player.body.body
	await _copy_done(link)
	HumanSeat._seat_cache.clear()
	for clips: bool in [false, true]:
		var case := "early %s, %s" % [point, "in the hidden clips" if clips else "at once"]
		var seat := _seat(link, point)
		if not _sit_check(not seat.is_empty(), case, "the point is not disclosed and depicted here"):
			return
		await _face_seat(link, seat)
		link.player_seat.log.clear()
		await _press_e()
		var t := 0.0
		while t < CASE_WAIT and not (link.player_seat.seated_point == point and human.seat.measuring
				and human.seat._quiet == clips):
			await get_tree().process_frame
			t += get_process_delta_time()
		if not _sit_check(t < CASE_WAIT, case, "the body was never measured on the seat (%s)" % [link.player_seat.log]):
			return
		Input.action_press("move_forward")
		var stood := await _wait_stood(link, case)
		var from := player.global_position
		await _hold(0.5)
		Input.action_release("move_forward")
		if stood and _sit_check(human._inst.visible and not human.seat.measuring and not human.is_sitting(), case,
					"the body is hidden, measured or seated after it stood") \
				and _sit_check(from.distance_to(player.global_position) > 0.2, case, "the player did not walk") \
				and _sit_check(human.seat_flexion(float(seat["height"])) == -INF, case, "half a measurement was kept"):
			print("PASS %s" % case)
	await _case_round(link, point)
	await _case_cancel(link, point)
	await _case_near(link, point)
	for at: float in AGAIN_S:
		await _case_again(link, point, at)


## E, E, E: the player sits, stands `at` seconds later and sits again, with the look unmeasured before each of them.
func _case_again(link: SliceLink, point: String, at: float) -> void:
	var case := "again %s, %.1f s" % [point, at]
	var human: Human = player.body.body
	var seat := _seat(link, point)
	await _face_seat(link, seat)
	HumanSeat._seat_cache.clear()
	link.player_seat.log.clear()
	if not await _seated_by_e(link, case, point):
		return
	await _hold(at)
	_sit_check(human.seat.measuring, case, "nothing was being measured when E was pressed again")
	await _press_e()
	if not await _wait_stood(link, case) \
			or not _sit_check(human._inst.visible and not human.seat.measuring, case, "hidden or measured once it stood"):
		return
	await _face_seat(link, seat)
	if not await _seated_by_e(link, case, point):
		return
	var t := 0.0
	while t < CASE_WAIT and human.is_settling():
		await get_tree().process_frame
		t += get_process_delta_time()
	var animated := human._tree.process_mode != Node.PROCESS_MODE_DISABLED \
		and human.skeleton.modifier_callback_mode_process != Skeleton3D.MODIFIER_CALLBACK_MODE_PROCESS_MANUAL
	var whole := _sit_check(t < CASE_WAIT and human.seat._seat_phase == "idle", case,
			"not seated after %.0f s (phase '%s')" % [t, human.seat._seat_phase]) \
		and _sit_check(human._inst.visible, case, "the seated body is invisible") \
		and _sit_check(animated, case, "the seated body is frozen")
	link.player_seat.log.clear()
	Input.action_press("move_forward")
	var stood := await _wait_stood(link, case)
	var from := player.global_position
	await _hold(0.5)
	Input.action_release("move_forward")
	if stood and _sit_check(from.distance_to(player.global_position) > 0.2, case, "the player did not walk") and whole:
		print("PASS %s" % case)


## E on the seat, until the world says the player sits there; not until the body has gone down ([method _sit_by_e]).
func _seated_by_e(link: SliceLink, case: String, point: String) -> bool:
	await _press_e()
	var t := 0.0
	while t < CASE_WAIT and not (link.player_seat.seated_point == point and link.player_seat.phase == "seated"):
		await get_tree().process_frame
		t += get_process_delta_time()
	return _sit_check(t < CASE_WAIT, case, "never seated (%s)" % [link.player_seat.log])


func _case_near(link: SliceLink, point: String, late := false) -> void:
	var case := "near %s" % point
	var seat := _seat(link, point)
	if not _sit_check(not seat.is_empty(), case, "the point is not disclosed and depicted here"):
		return
	var aim := await _face_seat(link, seat)
	if not _sit_check(aim.get("sit_point", "") == point, case, "the reticle meets %s, not the seat" % [aim]):
		return
	var eye := player.rig.first_person.global_position.y - player.global_position.y
	var sent_before := _sent.size()
	link.player_seat.log.clear()
	_watch(true)
	var sat := await _sit_by_e(link, case, point, 10.0)
	if not sat:
		_watch(false)
		return
	var cut := link.player_seat.log.has("SEATED %s CUT" % point)
	# what the E press sent, as it went out (AC-S34-8: compared with the 2D client's frame, never written by hand)
	for i in range(sent_before, _sent.size()):
		print("SIT-RECORD %s" % JSON.stringify({"token": _tokens[i], "request": _requests[i]}))
	var view := await _seated_view(case, eye)
	_watch(false)
	_eye_path(case, eye, float(view["eye_seated"]), cut)
	_view_path(case, seat, cut)
	if late:
		print("LATE %s: %d frames measured, down after %.2f s" % [case, _measured_frames, _down_after_s])
		_sit_check(_measured_frames == 0, case, "measured the body for %d frames, though its copy had" % _measured_frames)
		_sit_check(_down_after_s >= 0.0 and _down_after_s <= LATE_START_S, case,
			"the body went down %.2f s after it was seated, not within %.1f s" % [_down_after_s, LATE_START_S])
	# a movement key: one stand is sent, and the body moves nothing until the world says the player stands
	var at := player.global_position
	var moved := 0.0
	link.player_seat.log.clear()
	_watch(true)
	Input.action_press("move_forward")
	var t := 0.0
	while t < CASE_WAIT and _disclosed_seat(link) == point:
		await get_tree().process_frame
		t += get_process_delta_time()
		# a frame whose observation stood the player is not "before": on a `cut` seat the body is put back at the
		# point in that same frame (`adopt_server_position`), which is the world's answer, not a prediction
		if _disclosed_seat(link) != point:
			break
		moved = maxf(moved, at.distance_to(player.global_position))
	Input.action_release("move_forward")
	var stood := await _wait_stood(link, case)
	_watch(false)
	# a `cut` seat is left in one frame, the eye with it
	if stood and not cut:
		_eye_path("%s, standing up" % case, float(view["eye_seated"]), eye, false)
		_view_path("%s, standing up" % case, seat, false)
	var sent := _sent.slice(sent_before)
	view.merge({"case": "near", "point": point, "sent": sent, "moved_before_standing_m": moved,
		"log": link.player_seat.log})
	print("SIT-PLAY %s" % JSON.stringify(view))
	if stood and _sit_check(moved < 0.001, case, "the body moved %.3f m before the world said it stood" % moved) \
			and _sit_check(sent.count(SliceIntents.SIT) == 1 and sent.count(SliceIntents.STAND) == 1, case,
				"sent %s, not one sit and one stand" % [sent]):
		print("PASS %s" % case)


func _case_far(link: SliceLink, point: String) -> void:
	var case := "far %s" % point
	var seat := _seat(link, point)
	if not _sit_check(not seat.is_empty(), case, "the point is not disclosed and depicted here"):
		return
	await _aim_at((seat["at"] as Vector3) + Vector3.UP * float(seat["height"]) * 0.5)
	await _hold(0.2)
	var aim := link.aim()
	if not _sit_check(aim.get("sit_point", "") == point, case, "the reticle meets %s, not the seat" % [aim]):
		return
	var sent_before := _sent.size()
	link.player_seat.log.clear()
	if not await _sit_by_e(link, case, point, CASE_WAIT):
		return
	await _hold(0.5)
	link.player_seat.log.clear()
	await _press_e()
	var stood := await _wait_stood(link, case)
	var sent := _sent.slice(sent_before)
	print("SIT-PLAY %s" % JSON.stringify({"case": "far", "point": point, "sent": sent, "log": link.player_seat.log}))
	if stood and _sit_check(sent.has(SliceIntents.WALK_TO) and sent.count(SliceIntents.SIT) == 1
			and sent.count(SliceIntents.STAND) == 1, case, "sent %s, not walk-to, sit and stand" % [sent]):
		print("PASS %s" % case)
