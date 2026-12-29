extends SceneTree

## A resident turns as a person does, never in one frame (#1170), headless:
##
##   godot --headless --path clients/3d-spike --fixed-fps 60 --script res://scripts/checks/figure_turns_check.gd
##
## `SliceFigures` draws one person: they stand, walk to a seat, sit down, get up, and walk off the way they came, right
## behind them. At the world's own pace and at x12:
##
## 1. No frame turns them faster than a person turns on the spot (`Player.TURN_DEG_PER_S`), in the world's time.
## 2. Up from the seat they step onto the sit point without turning away from the seat's facing. For any later step,
##    however short, they turn.
## 3. They walk forwards, never backwards or sideways past a right angle to where they face.
## 4. They set off again and end where the world has them, facing as it says.
##
## Prints `[FAIL] …` lines and `figure_turns_check: PASS|FAIL`; exits non-zero on a failure.

const WHO := "check-person"
const PELVIS := Vector3(0.0, 0.0, -0.45)
const POINT := Vector3.ZERO
const HEIGHT_M := 0.45
## The recording leaves a body up to a few centimetres from the sit point: here this far past it, so that the step
## onto it goes backwards.
const PAST_M := 0.02
const ASIDE := Vector3(0.2, 0.0, 0.0)
const FROM := Vector3(0.6, 0.0, 1.5)
const BACK := Vector3(0.0, 0.0, -3.0)
const SCALES := [1, 12]
## A standing figure sways a little (0.034 degrees), degrees.
const SLACK_DEG := 0.05

var _fails := 0
var _figures: SliceFigures
var _yaw := NAN
var _fastest := 0.0
var _when := ""
var _stood := Vector3.INF
var _backwards := 0.0


func _init() -> void:
	_run.call_deferred()


func _fail(why: String) -> void:
	_fails += 1
	print("[FAIL] %s" % why)


func _run() -> void:
	process_frame.connect(_drawn)
	for scale: int in SCALES:
		await _case(scale)
	print("figure_turns_check: %s" % ("PASS" if _fails == 0 else "FAIL"))
	await SliceQuit.when_drained(self, 0 if _fails == 0 else 1)


func _case(scale: int) -> void:
	var stage := Node3D.new()
	root.add_child(stage)
	_figures = SliceFigures.new()
	_figures.world_root = stage
	_figures.layout = SliceLayout.new()
	_figures.time_scale = scale
	stage.add_child(_figures)
	_yaw = NAN
	_fastest = 0.0
	_stood = Vector3.INF
	_backwards = 0.0
	_observe(FROM, 0.0)
	var person: NPC = _figures.nodes[WHO]
	await _wait(0.5)
	_observe(POINT, 0.0, true)
	await _until("sitting down at x%d" % scale, func() -> bool: return person.body.seat._seat_phase == "idle")
	await _wait(0.5)
	_observe(POINT, 0.0)
	await _until("getting up at x%d" % scale, func() -> bool: return not _figures._seated.has(WHO))
	var astray := 0.0
	for i in 180:
		await process_frame
		astray = maxf(astray, absf(rad_to_deg(angle_difference(person.rotation.y, 0.0))))
	if astray > SLACK_DEG:
		_fail("x%d: up from the seat, the person turns %.0f degrees for the step to the sit point" % [scale, astray])
	if person.global_position.distance_to(POINT) > SliceFigures.ON_GOAL:
		_fail("x%d: up from the seat, the person stands %.0f mm from the sit point" % [scale, person.global_position.distance_to(POINT) * 1000.0])
	_observe(ASIDE, 0.0)
	var faced := 0.0
	for i in 180:
		await process_frame
		faced = maxf(faced, person.rotation.y)
	if absf(faced - PI / 2.0) > deg_to_rad(5.0):
		_fail("x%d: for a later step aside the person turns %.0f degrees, not 90" % [scale, rad_to_deg(faced)])
	_observe(BACK, 0.5)
	await _wait(8.0)
	if person.global_position.distance_to(BACK) > SliceFigures.ON_GOAL:
		_fail("x%d: the person ends %.2f m from where the world has them" % [scale, person.global_position.distance_to(BACK)])
	if absf(angle_difference(person.rotation.y, 0.5)) > deg_to_rad(SLACK_DEG):
		_fail("x%d: the person ends facing %.0f degrees, not %.0f" % [scale, rad_to_deg(person.rotation.y), rad_to_deg(0.5)])
	var most := Player.TURN_DEG_PER_S * scale
	print("TURNS x%d: at most %.0f degrees a second (%s), a person %.0f" % [scale, _fastest, _when, most])
	if _fastest > most * 1.001 + SLACK_DEG / root.get_process_delta_time():
		_fail("x%d: the person turns %.0f degrees a second (%s), a person %.0f" % [scale, _fastest, _when, most])
	if _backwards > 0.001:
		_fail("x%d: the person walks %.0f mm backwards" % [scale, _backwards * 1000.0])
	if _fastest == 0.0:
		_fail("x%d: the person never turned, so nothing was tried" % scale)
	_figures = null
	stage.queue_free()
	await process_frame


func _observe(at: Vector3, yaw: float, sits := false) -> void:
	_figures.observe({WHO: {"at": at, "yaw": yaw, "label": "Check"}})
	if sits:
		_figures.seat(WHO, PELVIS, 0.0, HEIGHT_M, POINT, POINT.z - PELVIS.z + PAST_M)
	else:
		_figures.unseat(WHO)


func _drawn() -> void:
	if _figures == null or not _figures.nodes.has(WHO):
		return
	var person: NPC = _figures.nodes[WHO]
	if not is_nan(_yaw):
		var rate := absf(rad_to_deg(angle_difference(_yaw, person.rotation.y))) / root.get_process_delta_time()
		if rate > _fastest:
			_fastest = rate
			_when = String(_figures._seated[WHO]["state"]) if _figures._seated.has(WHO) else "walking"
		# getting up and the step onto the sit point go as the recording ends, not as the person faces
		var walks: bool = not person.body.is_sitting() and not person.get_meta("got_up", false)
		if walks and not _figures._seated.get(WHO, {"state": "approach"})["state"] in ["seated", "rising"]:
			_backwards += maxf(0.0, -(person.global_position - _stood).dot(person.global_basis.z))
	_yaw = person.rotation.y
	_stood = person.global_position


func _until(what: String, done: Callable) -> void:
	for i in 9000:
		if done.call():
			return
		await process_frame
	_fail("%s did not end" % what)


func _wait(seconds: float) -> void:
	var t := 0.0
	while t < seconds:
		await process_frame
		t += root.get_process_delta_time()
