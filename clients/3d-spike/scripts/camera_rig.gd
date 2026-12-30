## Three cameras observing one body.
##
## The architectural point of this file is what it does *not* contain: no
## movement, no gravity, no input-to-velocity, no state that a mode switch could
## reset. `Player` owns all of that, exactly once. This rig is a passive
## observer -- it reads the body's transform and the shared look pitch every
## frame and writes three camera transforms. Switching mode calls
## `make_current()` on one of three cameras that already exist and are already
## positioned; nothing is created, freed, reparented or re-initialised, so
## position, velocity, orientation and collision state cannot be disturbed by a
## switch. That is the property the drive test measures.
##
##   Mode 1  FIRST_PERSON  the eye. No visible body (deliberately -- see README).
##   Mode 2  THIRD_REAR    behind and above: body, direction of travel, street.
##   Mode 3  THIRD_FRONT   ahead looking back: the character and what is behind.
##
## Both third-person cameras orbit the same pivot along the *view* axis, so
## looking up swings the camera down and vice versa. That is Minecraft's
## behaviour and it is the one people already have in their hands.
class_name CameraRig
extends Node3D

enum Mode { FIRST_PERSON = 0, THIRD_REAR = 1, THIRD_FRONT = 2 }

const MODE_NAMES := ["first person", "third person rear", "third person front"]

const FOV := 70.0
const NEAR := 0.05
const FAR := 1600.0

## Eye height, first person. Unchanged from the original controller.
const EYE_HEIGHT := 1.66
## The first-person eye's height while the body gives it (seated: its `Head` bone, `Player._held_step`, PR S34-f
## SD-34f-5); NAN: [constant EYE_HEIGHT].
var eye_height := NAN
## Orbit centre for both third-person cameras: roughly the shoulders.
const PIVOT_HEIGHT := 1.45

const REAR_DISTANCE := 3.40
const REAR_LIFT := 0.55
const FRONT_DISTANCE := 2.55
const FRONT_LIFT := 0.30

## Stop short of whatever the ray hit, so the near plane does not clip into it.
const COLLISION_MARGIN := 0.30
## Never pull closer than this to the pivot.
const MIN_DISTANCE := 0.45
## Pull in instantly, ease back out at this rate (m/s). Snapping outward pops.
const RETURN_SPEED := 7.0
## Whatever the boom is about to swing or be carried into is met on the way (#1143): the boom is swept again where it
## will be after each of AHEAD_STEPS steps of AHEAD_STEP_S if the body goes on moving and turning as it does, and it
## starts to shorten in time to arrive at that length at this rate (m/s). Unreal's Lyra sample calls this predictive
## avoidance. Only what comes as a surprise, or faster than this, still pulls the camera in at once.
const MEET_SPEED := 12.0
const AHEAD_STEP_S := 0.05
const AHEAD_STEPS := 9
const AHEAD_IN_HAND := 3
## The body's way ahead ends this far before a wall, so that no sweep starts in it.
const WALL_SHY := 0.05
## How much of the newest tick's motion goes into the motion looked ahead with: a mouse does not turn evenly.
const MOTION_SHARE := 0.5
## The boom lengthens only to what looking ahead has allowed for this many ticks (0.5 s). The look can arrive in jerks: at
## 30 frames a second it turns on every second tick, and a mouse is turned in strokes with a pause after each. Looking
## ahead then sees an edge come and go.
const HOLD_TICKS := 30
## Where the wall beside a doorway is felt for: this far from the opening's edge, and from this far before the wall to as
## far behind it (`_wall_beside`).
const BESIDE_M := 0.2
const FEEL_M := 0.3
## The boom is swept as a sphere of this radius, not a ray (what Godot's
## SpringArm3D does with a shape): a thin ray slips past a door jamb or a window
## mullion that the camera's near plane then cuts. Wider than the near plane's
## half-diagonal at NEAR and FOV.
const PROBE_RADIUS := 0.12
## A body that moved farther than this between two updates was put somewhere
## (a server placement, a correction, a probe), not walked: no walk or jog
## covers it in one physics tick. The boom then starts again from its full
## length at the new place, instead of easing out from wherever the old place
## had pulled it in -- which is how the first frame after the first placement
## started inside the character's head.
const JUMP_M := 1.0
## A boom shorter than this puts the camera inside the character's head and
## hair (the head's centre is ~0.25 m above the shoulder pivot, its radius with
## hair ~0.15 m, plus the near plane): the body is hidden while it lasts, the
## common third-person remedy for a camera pushed into its own character.
const HEAD_CLEAR_M := 0.75

## Look pitch in radians, shared by all three cameras -- one look direction,
## three viewpoints onto it.
var pitch := 0.0
## First-person head bob, written by the controller as (x, y) metres.
var bob := Vector2.ZERO

var mode: Mode = Mode.FIRST_PERSON

var first_person: Camera3D
var third_rear: Camera3D
var third_front: Camera3D

## Current (possibly pulled-in) boom length for the rear and front cameras.
var _rear_len := REAR_DISTANCE
var _front_len := FRONT_DISTANCE
## The pivot at the last update, to tell a placement from a walk (JUMP_M).
var _last_pivot := Vector3.INF
var _probe := SphereShape3D.new()
## The pivot's velocity (m/s) and the view's turning (its axis times radians a second), as looked ahead with.
var _carry := Vector3.ZERO
var _swing := Vector3.ZERO
var _last_view := Vector3.ZERO
## What looking ahead allowed the camera in use in the last HOLD_TICKS ticks.
var _coming := PackedFloat32Array()


func _ready() -> void:
	first_person = _camera("FirstPersonCamera", false)
	third_rear = _camera("ThirdPersonBackCamera", true)
	third_front = _camera("ThirdPersonFrontCamera", true)
	apply_mode(mode)


func _camera(nm: String, world_space: bool) -> Camera3D:
	var c := Camera3D.new()
	c.name = nm
	c.fov = FOV
	c.near = NEAR
	c.far = FAR
	# The third-person cameras are positioned in world space: they trail the
	# body rather than being welded to it, so inheriting its transform would
	# only have to be undone.
	c.top_level = world_space
	add_child(c)
	return c


func active() -> Camera3D:
	match mode:
		Mode.THIRD_REAR:
			return third_rear
		Mode.THIRD_FRONT:
			return third_front
		_:
			return first_person


func mode_name() -> String:
	var nm: String = MODE_NAMES[int(mode)]
	return nm


## first person -> third rear -> third front -> first person. The rig owns the
## order; the controller owns what else a switch has to keep in step (the body's
## visibility, the HUD), so this only reports the answer.
func next_mode() -> Mode:
	return ((int(mode) + 1) % MODE_NAMES.size()) as Mode


## Forget the collision pull-in state. Used after a teleport, where easing the
## boom outward from wherever the old one ended up would be nonsense: INF makes
## the next update place each camera at its full length, or at whatever the
## collision ray allows there.
func snap() -> void:
	_rear_len = INF
	_front_len = INF
	_last_pivot = Vector3.INF
	_carry = Vector3.ZERO
	_swing = Vector3.ZERO
	_coming.clear()


## Switch which of the three existing cameras the viewport draws from. This is
## the whole of a mode switch.
func apply_mode(m: Mode) -> void:
	mode = m
	_coming.clear()
	active().make_current()


## The first-person eye's height now, without the bob.
func eye() -> float:
	return EYE_HEIGHT if is_nan(eye_height) else eye_height


## Called by the controller from `_physics_process`, after `move_and_slide`:
## the body transform is then final for the tick, and a space query is legal.
## Reads the body, writes the cameras.
func update(delta: float) -> void:
	first_person.position = Vector3(bob.x, eye() + bob.y, 0.0)
	first_person.rotation = Vector3(pitch, 0.0, 0.0)

	var pivot := global_position + Vector3.UP * PIVOT_HEIGHT
	var view := view_direction()
	if _last_pivot == Vector3.INF or pivot.distance_to(_last_pivot) > JUMP_M:
		snap()
	_note_motion(pivot, view, delta)
	_rear_len = _place(third_rear, pivot, -view, REAR_DISTANCE, REAR_LIFT, view, _rear_len, delta)
	_front_len = _place(third_front, pivot, view, FRONT_DISTANCE, FRONT_LIFT, -view, _front_len, delta)


## Learns how the body moves and turns from this tick and the one before.
func _note_motion(pivot: Vector3, view: Vector3, delta: float) -> void:
	if _last_pivot != Vector3.INF and delta > 0.0:
		var axis := _last_view.cross(view)
		var turned := axis.normalized() * _last_view.angle_to(view)
		_carry = _carry.lerp((pivot - _last_pivot) / delta, MOTION_SHARE)
		_swing = _swing.lerp(turned / delta, MOTION_SHARE)
	_last_pivot = pivot
	_last_view = view


## Whether the active third-person camera sits so close to the pivot that it
## would draw from inside the character's head and shoulders: the boom pulled
## in below HEAD_CLEAR_M. First person is never "too close" -- it has no body.
func too_close() -> bool:
	match mode:
		Mode.THIRD_REAR:
			return _rear_len < HEAD_CLEAR_M
		Mode.THIRD_FRONT:
			return _front_len < HEAD_CLEAR_M
		_:
			return false


## Unit vector the player is looking along: body yaw combined with the shared
## pitch.
func view_direction() -> Vector3:
	var yaw_forward := -global_transform.basis.z
	return (yaw_forward * cos(pitch) + Vector3.UP * sin(pitch)).normalized()


## Put one third-person camera on a boom of length `want` pointing `away` from
## the pivot, pulled in to the first thing the boom hits, looking along `face`.
## Returns the boom length actually used, for the caller to carry forward.
func _place(cam: Camera3D, pivot: Vector3, away: Vector3, want: float, lift: float,
		face: Vector3, current: float, delta: float) -> float:
	# Fold the lift into the boom direction so one ray covers the real path.
	var to_ideal := away * want + Vector3.UP * lift
	var full := to_ideal.length()
	var dir := to_ideal / full

	var allowed := _clear_length(pivot, dir, full)
	# Pull in the instant something is in the way, a little sooner for what is coming; ease back out. Only the camera in
	# use looks ahead: nobody sees the others.
	var used := allowed
	if current < INF:
		var wanted := minf(allowed, _steady(_length_ahead(pivot, dir, full), current)) if cam == active() else allowed
		used = minf(allowed, clampf(wanted, current - MEET_SPEED * delta, current + RETURN_SPEED * delta))

	cam.global_position = pivot + dir * used
	cam.look_at(cam.global_position + face, Vector3.UP)
	return used


## `ahead`, the length looking ahead allows now; but no lengthening beyond what it allowed in all of the last HOLD_TICKS.
func _steady(ahead: float, current: float) -> float:
	_coming.append(ahead)
	if _coming.size() > HOLD_TICKS:
		_coming.remove_at(0)
	var least := ahead
	for one in _coming:
		least = minf(least, one)
	return minf(ahead, maxf(least, current))


## The longest the boom may be now and still shorten at MEET_SPEED to what it will be allowed a moment later, for each
## moment looked ahead to. AHEAD_IN_HAND steps early: an edge between two of those moments is noticed up to
## one step late, and a body that still gathers speed gets there sooner than its motion says. A wall ahead of the body
## ends its way.
func _length_ahead(pivot: Vector3, dir: Vector3, full: float) -> float:
	var least := full
	var turning := _swing.length()
	var speed := _carry.length()
	if turning < 0.01 and speed < 0.01:
		return least
	var way_on := _free_way(pivot, _carry / speed, speed * AHEAD_STEPS * AHEAD_STEP_S) - WALL_SHY if speed >= 0.01 else 0.0
	for i in range(1, AHEAD_STEPS + 1):
		var after := i * AHEAD_STEP_S
		var way := dir.rotated(_swing / turning, turning * after) if turning >= 0.01 else dir
		var clear := _clear_length(pivot + (_carry * after).limit_length(maxf(way_on, 0.0)), way, full)
		least = minf(least, clear + MEET_SPEED * maxf(after - AHEAD_IN_HAND * AHEAD_STEP_S, 0.0))
	return least


## How far along `dir` the camera may sit before it would be inside the world, or out through a doorway the body stands
## beside (`_doorway_length`).
func _clear_length(pivot: Vector3, dir: Vector3, full: float) -> float:
	var inside := _doorway_length(pivot, dir, full)
	var free := _free_way(pivot, dir, inside)
	return clampf(free - COLLISION_MARGIN, MIN_DISTANCE, inside) if free < inside else inside


## How far the boom's sphere goes from `from` along `dir`, at most `length`: the engine's own swept-shape query
## (`cast_motion`, the query SpringArm3D runs), a PROBE_RADIUS sphere against the built world, loose objects and every
## drawn prop's hull (`Build.CAMERA_MASK`).
func _free_way(from: Vector3, dir: Vector3, length: float) -> float:
	var world := get_world_3d()
	if world == null:
		return length
	var space := world.direct_space_state
	if space == null:
		return length
	_probe.radius = PROBE_RADIUS
	var q := PhysicsShapeQueryParameters3D.new()
	q.shape = _probe
	q.transform = Transform3D(Basis(), from)
	q.motion = dir * length
	# the ground, the art (the camera never passes through a drawn wall, 16f-b ARC-52), loose
	# objects and every drawn prop's hull
	q.collision_mask = Build.CAMERA_MASK
	var safe := space.cast_motion(q)
	return length if safe.is_empty() or safe[0] >= 1.0 else length * float(safe[0])


## How far along `dir` the camera may go before it leaves by a doorway the body stands beside: beside it, the opening
## is as closed to the camera as the wall it stands in, so the camera stays on the player's side. A body in front of the
## opening looks through it freely, and over a low fence beside a gate the camera looks as freely through the gate
## (`_wall_beside`). Every drawn door is in `SliceDoors.rows`, and every other doorway of a plainly drawn room in
## `SliceShells.ways`; its opening is taken as wide as the
## world's own walls leave it (`SliceClientBodies.DOOR_GAP`). A closed door changes nothing: its art stops the boom.
func _doorway_length(pivot: Vector3, dir: Vector3, full: float) -> float:
	var half := SliceClientBodies.DOOR_GAP * 0.5
	var least := full
	for door: Array in SliceDoors.rows + SliceShells.ways:
		var yaw: float = door[1]
		var out := Vector3(sin(yaw), 0.0, cos(yaw))
		var along := Vector3(cos(yaw), 0.0, -sin(yaw))
		var from := pivot - (door[0] as Vector3)
		var before := from.dot(out)
		# from the body to the wall's face on its own side, and how much of the boom goes that way
		var gap := before if before > 0.0 else -before - float(door[4])
		var toward := -dir.dot(out) if before > 0.0 else dir.dot(out)
		if gap <= 0.0 or gap >= full * toward or absf(from.dot(along)) < half:
			continue
		var hit := gap / toward
		if absf(from.dot(along) + dir.dot(along) * hit) < half and _wall_beside(door, from.dot(along) > 0.0, before > 0.0,
				pivot.y + dir.y * hit):
			least = minf(least, clampf(hit - COLLISION_MARGIN, MIN_DISTANCE, full))
	return least


## Whether a wall stands beside `door`'s opening at the height `y`, on its side `right` or left, for a boom that comes
## from outside or from inside.
func _wall_beside(door: Array, right: bool, outside: bool, y: float) -> bool:
	var yaw: float = door[1]
	var out := Vector3(sin(yaw), 0.0, cos(yaw))
	var along := Vector3(cos(yaw), 0.0, -sin(yaw)) * (1.0 if right else -1.0)
	var feel := out * (FEEL_M if outside else -float(door[4]) - FEEL_M)
	var from := (door[0] as Vector3) + along * (SliceClientBodies.DOOR_GAP * 0.5 + BESIDE_M) + feel
	from.y = y
	var through := float(door[4]) + 2.0 * FEEL_M
	return _free_way(from, -out if outside else out, through) < through
