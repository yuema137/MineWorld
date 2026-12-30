extends SceneTree

## The third-person cameras beside a doorway (#1143), headless:
##
##   godot --headless --path clients/3d-spike --script res://scripts/checks/camera_doorway_check.gd
##
## WORLD is drawn from its depiction, and the recorded observations of its places
## (`tests/fixtures/observations/layout/`) open its closed doors and draw the rooms behind them. At every door with a
## room behind it, a body without a server is put on both sides of the wall and moved, at 60 ticks a second:
##
## 1. **Turning beside the door.** At each spot of SPOTS_M along the wall and OFF_M away from it where a body can stand
##    with a wall before it, it turns once round in each way of TURNS: slowly, as fast as the turn keys do, with an uneven
##    hand, as the look arrives at 30 frames a second, on every second tick, and in strokes of 45 degrees twice a second
##    with a pause after each. After RUN_UP ticks the boom in use
##    shortens by no more than STEP_M in a tick and does not tremble (REVERSALS_A_SECOND), and at no time is its camera
##    more than SIDE_M beyond the wall's face inside the doorway.
## 2. **Walking out through the door.** The rear camera follows at its full length until the body is 1 m outside: what
##    stands beside an open way does not draw it in.
## 3. **Stepping aside in front of the door** from a standstill, while the rear camera looks out through it: the boom
##    shortens by no more than ASIDE_WALK_M or ASIDE_JOG_M a tick on the way to where the wall is behind the body.
##
## 4. **Walking up to the wall beside the door** and stopping at it: the rear camera, with open ground behind the body,
##    keeps its full length.
## 5. **Beside a gate in a low fence** (LOW_FENCED, in Lakeside) the camera looks out through the gate as freely as over
##    the fence; beside that world's doors in walls it does not.
## 6. **Beside an opening with a wall on one side and a low fence on the other**, built here since no world has one, the
##    opening is closed to a body beside the wall and open to one beside the fence, on both faces, whatever else stands
##    a metre from the fence.
## 7. **Put elsewhere** the camera does as one that has just been made there: it keeps nothing of where it was.
##
## 8. **At a doorway between two plainly drawn rooms** of every recorded world that has one, which is no drawn door, 1 and 2 hold as at a door, and 3 with
##    ASIDE_PASSAGE_M (#1150).
##
## A body that begins to turn right beside an edge gives no warning: there the boom still shortens at once, which RUN_UP
## leaves out. The numbers of the camera before #1143 are in the pull request.
##
## And on open ground both booms keep their full length.
##
## Prints `[FAIL] …` lines and `camera_doorway_check: PASS|FAIL`; exits non-zero on a failure.

const WORLD := "social-cafe"
const RECORDED := "res://../../tests/fixtures/observations/layout/%s.json"
const TICK := 1.0 / 60.0
## [the camera in use, how the look arrives, degrees a second]
const TURNS := [[CameraRig.Mode.THIRD_REAR, "evenly", 60.0], [CameraRig.Mode.THIRD_REAR, "evenly", 125.0],
	[CameraRig.Mode.THIRD_REAR, "with an uneven hand", 90.0], [CameraRig.Mode.THIRD_REAR, "in strokes", 90.0],
	[CameraRig.Mode.THIRD_REAR, "at 30 frames", 90.0],
	[CameraRig.Mode.THIRD_FRONT, "evenly", 125.0], [CameraRig.Mode.THIRD_FRONT, "at 30 frames", 90.0]]
const RUN_UP := 20
const SPOTS_M: Array[float] = [-3.0, -2.4, -1.8, -1.4, 1.4, 1.8, 2.4, 3.0]
const OFF_M: Array[float] = [0.4, 0.8, 1.4, 2.2]
## The most a boom may shorten in one tick while the body turns, in metres. `CameraRig.MEET_SPEED` allows 0.20; a post
## narrower than the angle between two moments looked ahead to costs up to 0.32. Before #1143 it was up to 2.99 m.
const STEP_M := 0.35
## The same for a body that sets off sideways, at a walk and at a jog: it can reach the door's edge, less than half a
## metre away, before the boom has shortened. Before #1143 it was 2.99 m at either pace.
const ASIDE_WALK_M := 0.5
const ASIDE_JOG_M := 1.1
## The same between two plainly drawn rooms, at either pace. The way there leads through two walls, and at 40 degrees the
## boom's line passes the far one's edge while the body still stands: measured 0.64. Drawn doors have such directions too,
## with falls of up to 2.1 m, which part 3 does not try (#1253).
const ASIDE_PASSAGE_M := 0.7
## How far past the wall's face a camera may be: the boom is never shorter than `CameraRig.MIN_DISTANCE`, so a body
## that touches the wall has it a little inside the opening.
const SIDE_M := 0.1
## How often a second a turning body's boom may change between shortening and lengthening, on average over a door's spots.
## A camera that looks ahead without `CameraRig.HOLD_TICKS` made 2.8 at its best door and 17 at its worst.
const REVERSALS_A_SECOND := 1.5
## A change of length smaller than this is none.
const STILL_M := 0.02
const FENCED_WORLD := "lakeside"
const LOW_FENCED := ["Cottages", "Square", "Shore", "Pier"]

var _fails := 0
## The spots a body turned at.
var _spots := 0
## The steps aside taken.
var _steps := 0


func _init() -> void:
	# Deferred: during _init the root is not yet in the tree.
	_run.call_deferred()


func _run() -> void:
	await _check_world(WORLD)
	await _check_fences(FENCED_WORLD)
	await _check_half_fenced()
	var passaged := 0
	for world in RecordedWorld.all():
		passaged += int(await _check_passages(world))
	_check(passaged > 0, "%d recorded worlds have doorways between plainly drawn rooms" % passaged, "none")
	print("camera_doorway_check: %s" % ("PASS" if _fails == 0 else "FAIL"))
	await SliceQuit.when_drained(self, 0 if _fails == 0 else 1)


func _check_world(world: String) -> void:
	var stage := Node3D.new()
	root.add_child(stage)
	SliceDoors.rows.clear()
	var depiction := SliceWorlds.open(world) as SliceDataDepiction
	var far := MineWorldFarField.load_for(SlicePack.select().dir, depiction.far_field_key(), "3d")
	var drawn := depiction.build(stage, far, true)
	await _settle()
	var opened := _open_doors(world, drawn)
	await _settle()
	var doors := SliceDoors.rows.filter(func(d: Array) -> bool: return str(d[3]) != "" or opened.has(d))
	_check(opened.size() > 0 and doors.size() > opened.size(), "%s: %d doors, %d of them opened by the world" % [world,
		doors.size(), opened.size()], "both kinds are wanted")
	var rig := CameraRig.new()
	stage.add_child(rig)
	rig.apply_mode(CameraRig.Mode.THIRD_REAR)
	for door: Array in doors:
		var label := "%s, %s at %.1f" % [world, door[2], (door[0] as Vector3).x]
		for inside: bool in [true, false]:
			_check_turns("%s, %s" % [label, "inside" if inside else "outside"], rig, door, inside)
		_check_walk_out(label, rig, door)
		_check_step_aside(label, rig, door)
	_check_up_to_the_wall(world, rig, doors)
	_check(_spots >= 200, "%s: a body turned at %d spots beside its doors" % [world, _spots], "too few")
	_check(_steps >= 100, "%s: %d steps aside" % [world, _steps], "too few")
	_check_open_ground(world, rig)
	stage.queue_free()
	await _settle()


## Opens the closed doors of `world` as `SliceLink` does; the opened doors' rows.
func _open_doors(world: String, drawn: Node3D) -> Array:
	var recorded: Array = JSON.parse_string(FileAccess.get_file_as_string(RECORDED % world))
	var layout := SliceLayout.new()
	var rooms: Array[MineWorldObservation] = []
	for frame: Variant in recorded:
		var o := MineWorldObservation.new(frame)
		var alone := SliceLayout.new()
		alone.learn(o)
		if alone.drawn_as.get(o.place(), "") == SliceLayout.STREET:
			layout.learn(o)
		else:
			rooms.append(o)
	var shells := SliceShells.load_pack(SlicePack.select().dir)
	var opened := []
	for o in rooms:
		if layout.drawn_as.get(o.place(), "") == SliceLayout.SHELL and layout.doors.get(o.place(), -1) >= 0:
			layout.learn(o)
			shells.observe(o, layout, drawn)
			opened.append(layout.door_of(o.place()))
	SliceShellDoors.new().observe(layout, shells, drawn)
	return opened


func _check_turns(label: String, rig: CameraRig, door: Array, inside: bool) -> void:
	var out := Vector3(sin(float(door[1])), 0.0, cos(float(door[1])))
	var along := Vector3(out.z, 0.0, -out.x)
	var side := -out if inside else out
	var face: Vector3 = (door[0] as Vector3) - (out * float(door[4]) if inside else Vector3.ZERO)
	var floor_y := SliceLayout.in_point(door).y if inside else (door[0] as Vector3).y
	var spots := 0
	var step := [0.0, ""]
	var past := [0.0, ""]
	var reversals := {}
	var seconds := {}
	for at in SPOTS_M:
		for off in OFF_M:
			var p := face + side * off + along * at
			p.y = floor_y
			if not _stands(p, face + side * maxf(off, 0.6)) or not _walled(p, -side, off):
				continue
			spots += 1
			for turn: Array in TURNS:
				rig.apply_mode(turn[0])
				_place(rig, p, 0.0)
				var rear: bool = turn[0] == CameraRig.Mode.THIRD_REAR
				var hand := RandomNumberGenerator.new()
				hand.seed = 1
				var kind := "%s, %s" % ["rear" if rear else "front", turn[1]]
				var before := INF
				var last_way := 0.0
				var yaw := 0.0
				var ticks := roundi(360.0 / float(turn[2]) / TICK) + RUN_UP + 1
				for t in ticks:
					yaw += float(turn[2]) * TICK * _arrives(turn[1], t, hand)
					rig.rotation.y = deg_to_rad(yaw)
					rig.update(TICK)
					var now := rig._rear_len if rear else rig._front_len
					var where := "%.1f m beside it, %.1f m from the wall, %d degrees round, %s" % [at, off, yaw, kind]
					if t >= RUN_UP:
						if before - now > step[0]:
							step = [before - now, where]
						if absf(now - before) > STILL_M:
							if last_way == signf(before - now):
								reversals[kind] = int(reversals.get(kind, 0)) + 1
							last_way = signf(now - before)
					var c := rig.active().global_position - face
					if absf(c.dot(along)) < SliceClientBodies.DOOR_GAP * 0.5 and -c.dot(side) > past[0]:
						past = [-c.dot(side), where]
					before = now
				seconds[kind] = float(seconds.get(kind, 0.0)) + (ticks - RUN_UP) * TICK
	rig.apply_mode(CameraRig.Mode.THIRD_REAR)
	if spots == 0:
		return
	_spots += spots
	_check(step[0] <= STEP_M, "%s: turning at %d spots, a boom shortens by at most %.2f m a tick" % [label, spots,
		step[0]], "%s" % step[1])
	_check(past[0] <= SIDE_M, "%s: turning, no camera goes more than %.2f m into the doorway" % [label, past[0]],
		"%s" % past[1])
	var most := [0.0, ""]
	for kind: String in reversals:
		var rate := float(reversals[kind]) / float(seconds[kind])
		if rate > most[0]:
			most = [rate, kind]
	_check(most[0] <= REVERSALS_A_SECOND, "%s: turning, a boom changes its way at most %.1f times a second" % [label,
		most[0]], "it trembles: %s" % most[1])


## How much of its steady pace a turn makes in tick `t`.
func _arrives(how: String, t: int, hand: RandomNumberGenerator) -> float:
	match how:
		"with an uneven hand":
			return hand.randf_range(0.5, 1.5)
		"at 30 frames":
			return 2.0 if t % 2 == 0 else 0.0
		"in strokes":
			return 2.0 if t % 30 < 15 else 0.0
	return 1.0


## Beside each door of `world`, in every direction: is the boom shorter than what stands in its way makes it? Never
## beside a gate in a low fence; somewhere beside a door in a wall.
func _check_fences(world: String) -> void:
	var stage := Node3D.new()
	root.add_child(stage)
	SliceDoors.rows.clear()
	var depiction := SliceWorlds.open(world) as SliceDataDepiction
	depiction.build(stage, MineWorldFarField.load_for(SlicePack.select().dir, depiction.far_field_key(), "3d"), true)
	await _settle()
	var rig := CameraRig.new()
	stage.add_child(rig)
	var fenced := 0
	var in_walls := 0
	for door: Array in SliceDoors.rows:
		var shorter := 0.0
		for off: float in [-2.0, -1.0, 1.0, 2.0]:
			for at: float in [-1.8, -1.3, 1.3, 1.8]:
				shorter = maxf(shorter, _shorter_beside(rig, door, off, at))
		if door[2] in LOW_FENCED:
			fenced += 1
			_check(shorter < 0.01, "%s, %s: over the fence and through its gate the camera looks alike" % [world, door[2]],
				"through the gate it is %.2f m nearer" % shorter)
		elif shorter > 0.5:
			in_walls += 1
	_check(fenced == LOW_FENCED.size() and in_walls >= 3, "%s: %d gates in low fences, %d doors in walls that are closed" % [
		world, fenced, in_walls], "%d and at least 3 are wanted" % LOW_FENCED.size())
	stage.queue_free()
	await _settle()


## The doorways of `world` that lead from one plainly drawn room to the next; false where there is none.
func _check_passages(world: String) -> bool:
	var w := RecordedWorld.draw(world, root, RecordedWorld.PLAIN_FAR_FIELD)
	await _settle()
	var ways := SliceShells.ways.duplicate()
	if ways.is_empty():
		w.shells.forget()
		w.stage.queue_free()
		await _settle()
		return false
	_check(ways.size() >= 2, "%s: %d doorways between plainly drawn rooms" % [world, ways.size()], "at least two are wanted")
	var rig := CameraRig.new()
	w.stage.add_child(rig)
	rig.apply_mode(CameraRig.Mode.THIRD_REAR)
	_spots = 0
	for way: Array in ways:
		var label := "%s, out of place %s" % [world, way[3]]
		for inside: bool in [true, false]:
			_check_turns("%s, %s" % [label, "inside" if inside else "outside"], rig, way, inside)
		_check_walk_out(label, rig, way)
		_check_step_aside(label, rig, way, ASIDE_PASSAGE_M, ASIDE_PASSAGE_M)
	_check(_spots >= 20, "%s: a body turned at %d spots beside its doorways" % [world, _spots], "too few")
	w.shells.forget()
	w.stage.queue_free()
	await _settle()
	return true


## By how much the rear boom of a body `off` metres before `door`'s wall (behind it below 0) and `at` metres beside its
## middle is shorter than what stands in its way makes it, at most, in all directions.
func _shorter_beside(rig: CameraRig, door: Array, off: float, at: float) -> float:
	var full := Vector2(CameraRig.REAR_DISTANCE, CameraRig.REAR_LIFT).length()
	var out := Vector3(sin(float(door[1])), 0.0, cos(float(door[1])))
	var p := (door[0] as Vector3) + out * off + Vector3(out.z, 0.0, -out.x) * at
	var pivot := p + Vector3.UP * CameraRig.PIVOT_HEIGHT
	var shorter := 0.0
	for turned in range(0, 360, 5):
		_place(rig, p, deg_to_rad(turned))
		var way := (rig.third_rear.global_position - pivot).normalized()
		var free := rig._free_way(pivot, way, full)
		var allowed := full if free >= full else maxf(free - CameraRig.COLLISION_MARGIN, CameraRig.MIN_DISTANCE)
		shorter = maxf(shorter, allowed - rig._rear_len)
	return shorter


## An opening at the origin that leads out to +Z: a wall 4 m high to its right (+X), a fence 0.9 m high to its left,
## and beside the fence two posts, out of reach of where a wall is felt for.
func _check_half_fenced() -> void:
	var stage := Node3D.new()
	root.add_child(stage)
	var thick := 0.2
	var half := SliceClientBodies.DOOR_GAP * 0.5
	_block(stage, Vector3(half, 0.0, -thick), Vector3(6.0, 4.0, thick))
	_block(stage, Vector3(-half - 6.0, 0.0, -thick), Vector3(6.0, 0.9, thick))
	for z: float in [-thick - 0.9, 0.9]:
		_block(stage, Vector3(-half - CameraRig.BESIDE_M - 0.05, 0.0, z - 0.05), Vector3(0.1, 4.0, 0.1))
	var door := [Vector3.ZERO, 0.0, "half fenced", "", thick]
	SliceDoors.rows.clear()
	SliceDoors.rows.append(door)
	await _settle()
	var rig := CameraRig.new()
	stage.add_child(rig)
	rig.apply_mode(CameraRig.Mode.THIRD_REAR)
	for off: float in [-1.4, 1.2]:
		var face := "outside" if off > 0.0 else "inside"
		var by_wall := _shorter_beside(rig, door, off, 1.5)
		var by_fence := _shorter_beside(rig, door, off, -1.5)
		_check(by_wall > 0.5, "an opening beside a wall is closed to the camera, %s" % face, "%.2f m" % by_wall)
		_check(by_fence < 0.01, "the same opening beside a fence is open to it, %s" % face, "%.2f m nearer" % by_fence)
	await _check_put_elsewhere(stage, rig)
	SliceDoors.rows.clear()
	stage.queue_free()
	await _settle()


## A camera held near by the wall is put before a block elsewhere, and one is made there. The block goes away: both are let
## out alike.
func _check_put_elsewhere(stage: Node3D, rig: CameraRig) -> void:
	var there := Vector3(20.0, 0.0, 0.0)
	var block := _block(stage, there + Vector3(-2.0, 0.0, 1.0), Vector3(4.0, 4.0, 0.2))
	await _settle()
	_place(rig, Vector3(1.5, 0.0, 0.6), PI)
	for t in CameraRig.HOLD_TICKS + RUN_UP:
		rig.rotation.y = PI + deg_to_rad(20.0 * sin(t * 0.2))
		rig.update(TICK)
	var fresh := CameraRig.new()
	stage.add_child(fresh)
	fresh.apply_mode(CameraRig.Mode.THIRD_REAR)
	for one: CameraRig in [rig, fresh]:
		one.global_position = there
		one.rotation.y = 0.0
		one.update(TICK)
	var held := fresh._rear_len
	block.free()
	await _settle()
	var apart := 0.0
	for t in RUN_UP:
		rig.update(TICK)
		fresh.update(TICK)
		apart = maxf(apart, absf(rig._rear_len - fresh._rear_len))
	_check(held < 1.5 and fresh._rear_len > held + 1.0 and apart < 0.01,
		"put elsewhere, the rear camera does as one just made there", "%.2f m apart (held at %.2f, then %.2f)" % [
		apart, held, fresh._rear_len])


## A solid box from its lowest corner.
func _block(stage: Node3D, corner: Vector3, size: Vector3) -> StaticBody3D:
	var body := StaticBody3D.new()
	body.collision_layer = Build.LAYER_WORLD
	var shape := CollisionShape3D.new()
	var box := BoxShape3D.new()
	box.size = size
	shape.shape = box
	body.add_child(shape)
	body.position = corner + size * 0.5
	stage.add_child(body)
	return body


## The rear camera of a body that walks straight out, from the door's in-point to 4 m into the street.
func _check_walk_out(label: String, rig: CameraRig, door: Array) -> void:
	var out := Vector3(sin(float(door[1])), 0.0, cos(float(door[1])))
	var start := SliceLayout.in_point(door)
	_place(rig, start, float(door[1]) + PI)
	# what the room itself allows behind the body
	var room := rig._rear_len
	var worst := 0.0
	var shortest := INF
	var before := INF
	var ticks := roundi((SliceLayout.DOOR_INSET + float(door[4]) + 4.0) / Player.WALK_SPEED / TICK)
	for t in ticks:
		rig.global_position = start + out * Player.WALK_SPEED * TICK * t
		rig.update(TICK)
		worst = maxf(worst, before - rig._rear_len) if before < INF else 0.0
		before = rig._rear_len
		if (rig.global_position - (door[0] as Vector3)).dot(out) < 1.0:
			shortest = minf(shortest, rig._rear_len)
	_check(worst <= STEP_M and shortest >= room - 0.01, "%s: walking out, the rear boom keeps %.2f of %.2f m" % [label,
		shortest, room], "it falls by %.2f m in a tick" % worst)


## A body in the street looks away from the door, or half to a side, and steps aside from the door's middle to 2 m
## beside it.
func _check_step_aside(label: String, rig: CameraRig, door: Array, walk_m := ASIDE_WALK_M, jog_m := ASIDE_JOG_M) -> void:
	var out := Vector3(sin(float(door[1])), 0.0, cos(float(door[1])))
	var along := Vector3(out.z, 0.0, -out.x)
	for pace: float in [Player.WALK_SPEED, Player.JOG_SPEED]:
		var worst := [0.0, ""]
		for turned: float in [-40.0, -20.0, 0.0, 20.0, 40.0]:
			for way: float in [-1.0, 1.0]:
				var start := (door[0] as Vector3) + out * 0.8
				# what stands in the body's own way would hide the edge behind it
				if rig._free_way(start + Vector3.UP * CameraRig.PIVOT_HEIGHT, along * way, 2.0) < 2.0:
					continue
				_place(rig, start, float(door[1]) + PI + deg_to_rad(turned))
				_steps += 1
				var before := INF
				var gone := 0.0
				var speed := 0.0
				while gone < 2.0:
					speed = minf(speed + Player.ACCEL * TICK, pace)
					gone += speed * TICK
					rig.global_position = start + along * way * gone
					rig.update(TICK)
					if before - rig._rear_len > worst[0] and before < INF:
						worst = [before - rig._rear_len, "turned %d degrees, %.2f m from the middle" % [turned, way * gone]]
					before = rig._rear_len
		_check(worst[0] <= (walk_m if pace == Player.WALK_SPEED else jog_m),
			"%s: stepping aside at %.1f m/s, the rear boom shortens by at most %.2f m a tick" % [label, pace, worst[0]],
			"%s" % worst[1])


## The rear camera of a body that jogs from the street straight at the wall 2 m beside each opened door, and stops
## against it, wherever nothing shortens the boom at the start and at the end.
func _check_up_to_the_wall(world: String, rig: CameraRig, doors: Array) -> void:
	var full := Vector2(CameraRig.REAR_DISTANCE, CameraRig.REAR_LIFT).length()
	var walks := 0
	var shortest := INF
	for door: Array in doors:
		var out := Vector3(sin(float(door[1])), 0.0, cos(float(door[1])))
		for at: float in [-2.0, 2.0]:
			var end := (door[0] as Vector3) + Vector3(out.z, 0.0, -out.x) * at + out * 0.3
			var open := _walled(end, -out, 0.3)
			for off: float in [0.0, 1.0, 2.0]:
				_place(rig, end + out * off, float(door[1]))
				open = open and rig._rear_len > full - 0.01
			if not open:
				continue
			walks += 1
			for t in roundi(2.5 / Player.JOG_SPEED / TICK):
				rig.global_position = end + out * maxf(2.0 - Player.JOG_SPEED * TICK * t, 0.0)
				rig.update(TICK)
				shortest = minf(shortest, rig._rear_len)
	_check(walks > 0 and shortest > full - 0.01, "%s: up to the wall at %d spots, the rear boom keeps %.2f of %.2f m" % [
		world, walks, shortest, full], "it is drawn in, or no spot is free")


## High over the roofs, where nothing is near.
func _check_open_ground(world: String, rig: CameraRig) -> void:
	_place(rig, Vector3(0.0, 200.0, 0.0), 0.0)
	var rear := Vector2(CameraRig.REAR_DISTANCE, CameraRig.REAR_LIFT).length()
	var front := Vector2(CameraRig.FRONT_DISTANCE, CameraRig.FRONT_LIFT).length()
	_check(is_equal_approx(rig._rear_len, rear) and is_equal_approx(rig._front_len, front),
		"%s: with nothing near, both booms have their full length" % world, "%.2f, %.2f" % [rig._rear_len, rig._front_len])


func _place(rig: CameraRig, at: Vector3, yaw: float) -> void:
	rig.global_position = at
	rig.rotation = Vector3(0.0, yaw, 0.0)
	rig.snap()
	rig.update(TICK)


## Whether a body at `p` overlaps nothing the camera meets, and no wall stands between it and `from_door`.
func _stands(p: Vector3, from_door: Vector3) -> bool:
	var space := root.get_world_3d().direct_space_state
	var ball := PhysicsShapeQueryParameters3D.new()
	var sphere := SphereShape3D.new()
	sphere.radius = 0.25
	ball.shape = sphere
	ball.transform = Transform3D(Basis.IDENTITY, p + Vector3.UP * CameraRig.PIVOT_HEIGHT)
	ball.collision_mask = Build.CAMERA_MASK
	if not space.intersect_shape(ball, 1).is_empty():
		return false
	var eye := Vector3(from_door.x, p.y, from_door.z) + Vector3.UP * CameraRig.PIVOT_HEIGHT
	return space.intersect_ray(PhysicsRayQueryParameters3D.create(eye, ball.transform.origin,
		Build.CAMERA_MASK)).is_empty()


## Whether a wall stands before a body at `p`, `off` metres away: a drawn doorway can be wider than the world's own.
func _walled(p: Vector3, way: Vector3, off: float) -> bool:
	var eye := p + Vector3.UP * CameraRig.PIVOT_HEIGHT
	return not root.get_world_3d().direct_space_state.intersect_ray(PhysicsRayQueryParameters3D.create(eye,
		eye + way * (off + 0.4), Build.CAMERA_MASK)).is_empty()


func _settle() -> void:
	for i in 3:
		await physics_frame


func _check(ok: bool, what: String, else_what: String) -> void:
	if ok:
		print("  ok: %s" % what)
	else:
		_fails += 1
		print("[FAIL] %s: %s" % [what, else_what])
