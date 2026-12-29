## The walker. One movement implementation, three cameras observing it.
##
## Minecraft is the *control* reference and nothing else (ART_DIRECTION sec.9):
## WASD, mouse look, gravity, collision, and Space to jump -- added at the
## operator's request after playing it, at a human height rather than
## Minecraft's (see JUMP_HEIGHT). Speeds are real human speeds, not game speeds: 1.45 m/s
## stroll, 3.1 m/s jog. Eye height 1.66 m. Those three numbers do more for the
## "am I a person in a town" feeling than any amount of geometry.
##
## Everything that decides where the body is lives in this file and nowhere
## else. The three cameras (`camera_rig.gd`) only read it. Pressing the camera
## key changes which camera the viewport draws from -- it does not touch
## position, velocity, rotation, the collision shape or the floor state, and
## `--drive` measures that rather than trusting it.
class_name Player
extends CharacterBody3D

const WALK_SPEED := 1.45
const JOG_SPEED := 3.10
## How fast the world walks me, metres per world second (my disclosed `gait`; movement's default 1.34 m/s), and
## the time scale (`ARC-69`): the keys move me at their product, as the world draws everyone else (`ARC-391`,
## Q-RP-2 A), never faster than its strides can be reported (`MineWorldKeyReports`). The link sets both.
var world_speed := 1.34
var time_scale := 1
const ACCEL := 9.0
const DECEL := 12.0
const EYE_HEIGHT := CameraRig.EYE_HEIGHT
## A person's collision capsule: the server's default person, bodies'
## `PERSON_RADIUS` 250 mm (the operator's ruling of 2026-10-08: adult shoulder
## breadth 40-46 cm, chest depth 25-30 cm; Fruin (1971) pedestrian body ellipse
## 0.61 x 0.46 m) and `PERSON_HEIGHT` 1 720 mm (step-11 SD-B2), which no
## observation discloses yet because every person is that capsule (QP-6, QE-7).
## The player's own body and every perceived person's collider use it
## (step-15 §4.2, QS14-3; step-11 §22 SD-E2); `--world --bodies` B-r holds it
## to what the server does, by behaviour. Once per-person shapes are disclosed,
## the client reads them instead.
const CAPSULE_RADIUS := 0.25
const CAPSULE_HEIGHT := 1.72
## What the body collides with: the ground, the scene's walk aids (the slopes that
## make a drawn step a walk, `Build.LAYER_WALK_AID`, PR S36-P4b), the current
## place's disclosed walls and solids, perceived people and loose objects
## (step-11 §22 SD-E3) -- and the scene's art while nothing is disclosed
## (`ART_LAYER`, `set_art_blocks`). Every contact is prediction only; the server
## decides every stride.
const COLLIDES_WITH := Build.LAYER_WORLD | Build.LAYER_WALK_AID | Build.LAYER_DISCLOSED \
	| Build.LAYER_BODIES | Build.LAYER_OBJECTS
## Art (walls, façades, furniture drawn by a depiction) stops the body only where
## the current place discloses no `place-shape` (16f-b, `ARC-52`: art only
## decorates; a place without disclosure keeps its art blocking, because nothing
## else would). The promenade, which never connects, keeps it always.
const ART_LAYER := Build.LAYER_ART
## Press-through (step-11 §22 SD-E5): the input points into a person or an
## object when its dot with the contact normal is below this.
const PRESS_DOT := -0.5
## How far ahead along the input the press is tested when the body stands
## still against what it presses into (a size of a probe, not a rule).
const PRESS_PROBE := 0.02
## What a press-through stride may pass: people and objects are the server's to
## resolve, so the cast that bounds the wished stride meets the scene (with its
## walk aids, which the body rides) and walls only (and art while art blocks,
## `set_art_blocks`).
const PRESS_CAST_MASK := Build.LAYER_WORLD | Build.LAYER_WALK_AID | Build.LAYER_DISCLOSED
const MOUSE_SENS := 0.0016
const PITCH_LIMIT := deg_to_rad(84.0)

## The controller's gravity. Stronger than 9.81 on purpose and unchanged from
## the accepted movement feel: a walking body that drops off a kerb at real g
## floats.
const GRAVITY := 22.0
## How high a jump lifts the feet, in metres. 0.45, not Minecraft's 1.25: a
## standing adult's jump clears roughly 0.4-0.5 m, and this is a person in a
## town, not a block-climber. The body leaves the ground at sqrt(2 g h), so
## at GRAVITY the jump lasts 2v/g = 0.40 s.
##
## It is rendered movement, local to the client (CLAUDE.md sec.4 rule 14) --
## not a server action. A connected client reports position, not jumps, and a
## jump changes height for 0.4 s and xy not at all, so it cannot carry the body
## past anything the server measures in the plane.
const JUMP_HEIGHT := 0.45
const JUMP_VELOCITY := sqrt(2.0 * GRAVITY * JUMP_HEIGHT)

## Fixed, so the player character looks the same on every run.
const BODY_SEED := 90210
const BODY_HEIGHT := 1.75

signal camera_mode_changed(mode_name: String)

@export var look_enabled := true
## Set by the scripted runner: headless has no capturable mouse, so the
## capture check would otherwise swallow every synthetic motion event.
var scripted_look := false
## Set by a scripted runner that turns the body itself and sends no mouse
## motion. Then every mouse motion is the real cursor crossing the capture
## window, and it would turn the view between the runner's turn and its
## capture: the slice's frames and its talk target varied from run to run with
## every person in the same place (2026-10-07).
var ignore_mouse_look := false
## The player's look settings (SET-b; `clients/shared/SETTINGS.md` §3). The defaults are today's look, so a
## client that never calls `set_look` (the promenade) looks exactly as before.
var look_scale := 1.0
var invert_look_y := false

## The two look settings, from the settings value (`look_scale()`, `invert_y`): called at start and on every
## Apply. Nothing else reads a setting here.
func set_look(scale: float, invert_y: bool) -> void:
	look_scale = scale
	invert_look_y = invert_y

## The three cameras. Not a movement system -- a passive observer.
var rig: CameraRig
## The visible character. Hidden in first person.
var body: NPC
## The first-person camera under its old name, for callers that want the eye.
var cam: Camera3D

var _bob := 0.0
var _speed_smooth := 0.0


## Whether the scene's art stops the body now (`ART_LAYER`): true until a place
## discloses its walls.
var art_blocks := true


## Art stops the body (`on`), or only the disclosed walls do. Called by the link
## whenever the current place's disclosed geometry is rebuilt.
func set_art_blocks(on: bool) -> void:
	art_blocks = on
	collision_mask = COLLIDES_WITH | (ART_LAYER if on else 0)


func _ready() -> void:
	collision_layer = 0
	set_art_blocks(art_blocks)
	floor_max_angle = deg_to_rad(52.0)
	floor_snap_length = 0.4

	var cs := CollisionShape3D.new()
	var cap := CapsuleShape3D.new()
	cap.radius = CAPSULE_RADIUS
	cap.height = CAPSULE_HEIGHT
	cs.shape = cap
	cs.position = Vector3(0, CAPSULE_HEIGHT * 0.5, 0)
	add_child(cs)

	rig = CameraRig.new()
	rig.name = "CameraRig"
	add_child(rig)
	cam = rig.first_person

	_make_body()
	_sync_body()

	if look_enabled:
		Input.mouse_mode = Input.MOUSE_MODE_CAPTURED


## The visible player character. The NPC mannequin *is* the character model
## (decision ARC-4 -- real proportions, ordinary clothing, no face): same
## palette, same limbs, same code. Two of the three camera modes exist to look
## at a character, and reusing that mannequin was the alternative to writing a
## second one, which would have been more work and less coherent. Here it is
## driven by the controller's measured ground speed instead of by a path.
func _make_body() -> void:
	var rng := RandomNumberGenerator.new()
	rng.seed = BODY_SEED
	body = NPC.make(rng, NPC.Pose.PUPPET, BODY_HEIGHT, true)
	body.name = "Body"
	# The mannequin is authored facing its local +Z, which is the convention
	# npc.gd steers by (`rotation.y = atan2(facing.x, facing.z)`). The
	# controller uses Godot's own forward, -Z. Without this the character walks
	# backwards through the town, which the third-person shots show instantly.
	body.rotation.y = PI
	add_child(body)


## First person deliberately shows no body. A convincing first-person body is a
## separate problem -- mesh culling, animation clipping, the camera sitting
## inside the head -- and is explicitly out of scope for this spike.
func _sync_body() -> void:
	body.visible = rig.mode != CameraRig.Mode.FIRST_PERSON and not rig.too_close()


## Whether the active third-person camera was last found too close to the head
## (`CameraRig.too_close`), as last synced to the body's visibility.
var _too_close := false


## first person -> third rear -> third front -> first person.
func cycle_camera() -> CameraRig.Mode:
	set_camera(rig.next_mode())
	return rig.mode


## Everything a mode switch does. Note what is absent: no teleport, no velocity
## change, no re-spawn, no reset of anything the controller owns.
func set_camera(m: CameraRig.Mode) -> void:
	rig.apply_mode(m)
	_sync_body()
	camera_mode_changed.emit(rig.mode_name())


func _unhandled_input(event: InputEvent) -> void:
	if not (look_enabled or scripted_look):
		return
	var looking := scripted_look or Input.mouse_mode == Input.MOUSE_MODE_CAPTURED
	if event is InputEventMouseMotion and looking and not ignore_mouse_look:
		look((event as InputEventMouseMotion).relative)
	elif event.is_action_pressed("camera_cycle"):
		cycle_camera()
	elif event.is_action_pressed("ui_cancel"):
		Input.mouse_mode = (Input.MOUSE_MODE_VISIBLE
			if Input.mouse_mode == Input.MOUSE_MODE_CAPTURED
			else Input.MOUSE_MODE_CAPTURED)
	elif event is InputEventMouseButton and Input.mouse_mode == Input.MOUSE_MODE_VISIBLE:
		Input.mouse_mode = Input.MOUSE_MODE_CAPTURED


## Turns the view by one mouse motion of `relative` counts, scaled by the look settings (SET-b). Mouse
## motion reaches this through `_unhandled_input`; a probe drives it directly, so OS cursor motion cannot
## add to a measurement.
func look(relative: Vector2) -> void:
	var sense := MOUSE_SENS * look_scale
	var pitch_sign := -1.0 if invert_look_y else 1.0
	rotate_y(-relative.x * sense)
	if held:
		_looked = true
		_face_body()
		_place_view()
	rig.pitch = clampf(rig.pitch - relative.y * sense * pitch_sign, -PITCH_LIMIT, PITCH_LIMIT)


## Jumps made since start, for the drive test's "no jump in mid-air" check.
var jumps := 0

## Held by a seat (PR S34-f C5, `SlicePlayerSeat`): the world says this person sits, so the controller moves
## nothing -- no stride, no jump, no gait -- until it says they stand. A movement key pressed meanwhile is reported
## once per press ([signal move_wished]); what it does is the seat's (it asks to stand), never a step here.
var held := false
signal move_wished
## Whether a movement key asked for a stride in the last physics step (the link's doorway hold reads it).
var wishes_to_move := false
var _held_wish := false
## How fast a person turns on the spot, degrees a second: the mean of healthy adults, 124 and 126 by two sensors (30
## people, table 2 of https://pmc.ncbi.nlm.nih.gov/articles/PMC9737758/).
const TURN_DEG_PER_S := 125.0
## Held: where the body faces (as this controller's yaw). The view turns with it until the player looks round; from then
## on the view is the player's alone (#930).
var held_yaw := 0.0
var _looked := false
## Held by a seat: from it to where the body stood before it sat down. The cameras go from there to the seat, and back, by
## how far the body has sat (`HumanSeat.share`), so the view never jumps to the seat (#930).
var view_from := Vector3.ZERO
## How far the cameras have come from there, 0..1.
var _view_share := 0.0


func _physics_process(delta: float) -> void:
	if held:
		_held_step(delta)
		return
	var driving := look_enabled or scripted_look
	if not is_on_floor():
		velocity.y -= GRAVITY * delta
	else:
		velocity.y = -0.2
		# Only from the floor: is_on_floor() is false for the whole flight, so a
		# second press in the air does nothing -- there is no double jump.
		if driving and Input.is_action_just_pressed("jump"):
			velocity.y = JUMP_VELOCITY
			jumps += 1

	var wish := Vector3.ZERO
	if driving:
		var ix := Input.get_axis("move_left", "move_right")
		var iz := Input.get_axis("move_forward", "move_back")
		wish = (transform.basis * Vector3(ix, 0, iz))
		if wish.length() > 1.0:
			wish = wish.normalized()

	wishes_to_move = wish != Vector3.ZERO

	var base := world_speed * (JOG_SPEED / WALK_SPEED) if (driving and Input.is_action_pressed("jog")) else world_speed
	var target_speed := minf(base * float(maxi(1, time_scale)), MineWorldKeyReports.fastest(delta))
	var target := wish * target_speed
	var flat := Vector3(velocity.x, 0, velocity.z)
	var rate := ACCEL if wish.length() > 0.01 else DECEL
	flat = flat.move_toward(target, rate * delta)
	velocity.x = flat.x
	velocity.z = flat.z

	if not is_zero_approx(angle_difference(body.rotation.y, PI)):  # it faced its seat, not where the player looks
		body.rotation.y = rotate_toward(body.rotation.y, PI, deg_to_rad(TURN_DEG_PER_S) * maxi(1, time_scale) * delta)
	move_and_slide()
	_press_through(wish, target_speed * delta)
	_glide_step(delta)

	var ground_speed := Vector3(velocity.x, 0, velocity.z).length()
	_speed_smooth = lerpf(_speed_smooth, ground_speed, delta * NPC.GAIT_PER_S)

	# Head bob, kept small on purpose. Enough to say "you are walking", not
	# enough to read as a camera effect. First person only: a bobbing
	# third-person camera reads as a fault rather than as footsteps.
	_bob += delta * _speed_smooth * 4.3
	var amp := clampf(_speed_smooth / JOG_SPEED, 0.0, 1.0) * 0.035
	rig.bob = Vector2(cos(_bob * 0.5) * amp * 0.6, sin(_bob) * amp)

	# The same mannequin the NPCs use, walking at the speed the body is
	# actually moving.
	body.step(delta, _speed_smooth, float(maxi(1, time_scale)), ground_speed)

	# Cameras last: the body transform is final for this tick, and the
	# third-person collision ray is a space query, which is legal here.
	rig.update(delta)
	# A boom pulled in to the head (a wall or a window right behind) would draw
	# from inside the character: the body is hidden while that lasts. Synced on
	# the change only, so a script that shows the body on purpose keeps it.
	var close := rig.too_close()
	if close != _too_close:
		_too_close = close
		_sync_body()


## The held first-person eye: on the way from the standing eye to the body's `Head` bone, and back, by how far the body
## has sat; seated, it is at the bone (SD-34f-5). While the body is measured on the seat, hidden and in poses that are
## not where the person is, the eye stays where it was (#903).
func _held_eye() -> float:
	var human: Human = body.body if body != null else null
	if human == null:
		return NAN
	if human.seat.measuring:
		return rig.eye_height
	return human.seat.held_eye(EYE_HEIGHT, head_height())


## One tick held by a seat: nothing moves and no correction is drawn any more; the first-person eye follows the body
## ([method _held_eye]); a movement key's first frame is reported.
func _held_step(delta: float) -> void:
	velocity = Vector3.ZERO
	if gliding():
		end_glide()
	var driving := look_enabled or scripted_look
	var wish := driving and (Input.get_vector("move_left", "move_right", "move_forward", "move_back") != Vector2.ZERO
		or Input.is_action_pressed("jump"))
	if wish and not _held_wish:
		move_wished.emit()
	_held_wish = wish
	_speed_smooth = 0.0
	rig.bob = Vector2.ZERO
	_follow_drawn_head()
	rig.eye_height = _held_eye()
	_hold_view(delta)
	rig.update(delta)


## The cameras between the sit point and the seat, one tick on. A seat taken in one frame has its hips there at once: the
## view then takes the time of the pose's cross-fade. While the body is measured they stay.
func _hold_view(delta: float) -> void:
	var human: Human = body.body if body != null else null
	if human != null and not human.seat.measuring:
		_view_share = move_toward(_view_share, human.seat.share, delta / Human.SEAT_XFADE_S)
	_place_view()


func _place_view() -> void:
	# a seat stands at its place's height, and the street's pavement is drawn higher: who stands there sees from over it
	var stands := _stands_at(global_position)
	var over := 0.0 if is_nan(stands) else stands - global_position.y
	rig.position = (global_transform.basis.inverse() * view_from + Vector3.UP * over) * (1.0 - _view_share)


## The `Head` bone's height above this node (metres) as the body was last drawn, or NAN without a skinned body.
## Held, the eye takes it from every skeleton update ([method _on_drawn]): the pose is animated every drawn frame
## and physics ticks fall between them, so an eye set only per tick trailed a moving head by up to a tick
## (measured 10 mm while a seat's cross-fade raised the head, `client_3d_sit_player`, 2026-12-08).
func head_height() -> float:
	var human: Human = body.body if body != null else null
	if human == null or human.skeleton == null:
		return NAN
	if human.skeleton == _drawn_skeleton and not is_nan(_drawn_head):
		return _drawn_head
	return _head_now(human.skeleton)


## The skeleton whose updates the held eye follows, and its `Head` height at the last one (NAN before any).
var _drawn_skeleton: Skeleton3D
var _drawn_head := NAN


func _head_now(sk: Skeleton3D) -> float:
	var b := sk.find_bone("Head")
	if b < 0:
		return NAN
	return (sk.global_transform * sk.get_bone_global_pose(b)).origin.y - global_position.y


## Follows the body's skeleton: each update (after every modifier, the pose drawn this frame) records the head
## and, while held, puts the first-person eye there at once.
func _follow_drawn_head() -> void:
	var human: Human = body.body if body != null else null
	var sk: Skeleton3D = human.skeleton if human != null else null
	if sk == _drawn_skeleton:
		return
	if _drawn_skeleton != null and is_instance_valid(_drawn_skeleton) \
			and _drawn_skeleton.skeleton_updated.is_connected(_on_drawn):
		_drawn_skeleton.skeleton_updated.disconnect(_on_drawn)
	_drawn_skeleton = sk
	_drawn_head = NAN
	if sk != null:
		sk.skeleton_updated.connect(_on_drawn)


func _on_drawn() -> void:
	_drawn_head = _head_now(_drawn_skeleton)
	# assumes the held eye has no bob: `_held_step` sets `rig.bob` to zero every tick while held, so this is the
	# position `CameraRig.update` would give; a bob while held would need `update` here instead
	if held and rig != null:
		rig.eye_height = _held_eye()
		rig.first_person.position.y = rig.eye() + rig.bob.y


## A seat takes the body: it faces where the player looks, until [method turn_held].
func hold() -> void:
	held = true
	velocity = Vector3.ZERO
	held_yaw = rotation.y
	_looked = false


## The held body turns to face `yaw`, and the view with it unless the player has looked round.
func turn_held(yaw: float) -> void:
	if not _looked:
		rotation.y += angle_difference(held_yaw, yaw)
	held_yaw = yaw
	_face_body()


func _face_body() -> void:
	body.rotation.y = PI + angle_difference(rotation.y, held_yaw)


## The held body has just been put on the seat, `from` it (world) its sit point: this very frame is still seen from there.
func view_seat_from(from: Vector3) -> void:
	view_from = from
	_view_share = 0.0
	_place_view()


## Back to the controller (the seat let go): the eye returns to standing height.
func release_hold() -> void:
	held = false
	_held_wish = false
	rig.eye_height = NAN
	view_from = Vector3.ZERO
	rig.position = Vector3.ZERO


## PRESS-THROUGH (step-11 §22 SD-E5). A body stopped locally at a person never
## asks the server to nudge them, so when this frame's slide met a person or an
## object and the input points into it, the travel the input wished for is
## counted, and the link reports the intended point (`intended_point`) instead
## of the body's. The server decides what that stride achieves -- a nudge, a
## push, a jam, a stop -- and the correction rule draws its answer.
##
## The direction pressed into, while pressing (Vector3.ZERO otherwise), and the
## travel wished for along it since the link last reported.
var press_dir := Vector3.ZERO
var pressed_travel := 0.0


func _press_through(wish: Vector3, step: float) -> void:
	var into := Vector3.ZERO
	var flat_wish := Vector3(wish.x, 0, wish.z)
	if flat_wish.length() > 0.01:
		var dir := flat_wish.normalized()
		# This frame's slides, and -- because a body held against a capsule
		# reports the contact only on the frames it moves into it -- a test of
		# the next step along the input, which meets whatever the input presses
		# into first (a wall first means it presses into a wall).
		var hits: Array[KinematicCollision3D] = []
		for i in range(get_slide_collision_count()):
			hits.append(get_slide_collision(i))
		var ahead := KinematicCollision3D.new()
		if test_move(global_transform, dir * maxf(step, PRESS_PROBE), ahead):
			hits.append(ahead)
		for c in hits:
			var o := c.get_collider() as CollisionObject3D
			if o == null or (o.collision_layer & (Build.LAYER_BODIES | Build.LAYER_OBJECTS)) == 0:
				continue
			var n := c.get_normal()
			n.y = 0.0
			if n.length() > 0.01 and dir.dot(n.normalized()) < PRESS_DOT:
				into = dir
				break
	if into == Vector3.ZERO:
		press_dir = Vector3.ZERO
		pressed_travel = 0.0
		return
	press_dir = into
	pressed_travel += step


## The point the input wished the body at: a capsule cast from the body along
## `press_dir` for `pressed_travel`, at most `most` metres, against walls only (`PRESS_CAST_MASK`).
func intended_point(most: float) -> Vector3:
	if press_dir == Vector3.ZERO or pressed_travel <= 0.0:
		return global_position
	var wished := press_dir * minf(pressed_travel, most)
	return global_position + wished * _clear_share(wished, PRESS_CAST_MASK | (ART_LAYER if art_blocks else 0))


## The link reported: the wished travel starts again.
func reported() -> void:
	pressed_travel = 0.0


## THE GLIDE (step-11 §22 SD-E8, ARC-50). A correction puts the body at the server's place at once, so what it reports
## next starts there. Only the drawing, the visible body and the cameras, stays behind and catches up over
## GLIDE_SECONDS of wall time; after a correction over GLIDE_UP_TO it does not trail. It never reaches into anything
## drawn (B-a, B-b of §22.4): it is cut where the way back from the body meets something. Before #984 the body itself
## glided, stopped at a person or a table in its way, and reported its next strides from there. Frame `delta` is wall
## time: the world's time scale is never read (SD-E11, ARC-67).
const GLIDE_SECONDS := 0.12
const GLIDE_UP_TO := 1.0

## From the body to where it is drawn, and the wall seconds until it is drawn where it is.
var _trail := Vector3.ZERO
var _glide_time := 0.0


## How far above or below the point it is put at the body looks for its ground: twice the highest kerb (0.15 m).
const PUT_SEARCH_M := 0.3


## The world put this person at `at`, at once: on what a body stands on there, for the world names no height (#1180). Where
## nothing is found it falls from a little above `at`.
func put(at: Vector3) -> void:
	var human: Human = body.body if body != null else null
	var was := human.global_position if human != null else Vector3.ZERO
	var stands := _stands_at(at)
	global_position = at + Vector3.UP * 0.02 if is_nan(stands) else Vector3(at.x, stands, at.z)
	velocity = Vector3.ZERO
	end_glide()
	if human != null:
		human.moved(human.global_position - was)


## The height of what a body stands on at `at`, no further than PUT_SEARCH_M above or below it; NAN for nothing.
func _stands_at(at: Vector3) -> float:
	var up := Vector3.UP * PUT_SEARCH_M
	var hit := get_world_3d().direct_space_state.intersect_ray(PhysicsRayQueryParameters3D.create(at + up, at - up,
		Build.LAYER_WORLD | Build.LAYER_WALK_AID))
	return NAN if hit.is_empty() else (hit["position"] as Vector3).y


## Move the body to `target` (only x and z; the floor keeps its height). True if the drawing went with it at once.
func correct_to(target: Vector3) -> bool:
	var from := drawn_at()
	var far := Vector2(target.x - global_position.x, target.z - global_position.z).length() > GLIDE_UP_TO
	velocity = Vector3(0.0, velocity.y, 0.0)
	global_position = Vector3(target.x, maxf(global_position.y, target.y) if far else global_position.y, target.z)
	if far:
		end_glide()
		return true
	_glide_time = GLIDE_SECONDS
	_draw_behind(from - global_position)
	return false


## Where the body is drawn: at the body, except while a correction is being drawn.
func drawn_at() -> Vector3:
	return global_position + _trail


## Whether a correction is still being drawn.
func gliding() -> bool:
	return _glide_time > 0.0


## The body is drawn where it is, from now on: it was put somewhere, or a seat takes it.
func end_glide() -> void:
	_glide_time = 0.0
	_draw_behind(Vector3.ZERO)


func _glide_step(delta: float) -> void:
	if _glide_time <= 0.0:
		return
	var left := 1.0 - minf(delta / _glide_time, 1.0)
	_glide_time = maxf(_glide_time - delta, 0.0)
	_draw_behind(_trail * left)


## Draws the visible body and the cameras `trail` away from the body, or as far that way as nothing drawn is met.
func _draw_behind(trail: Vector3) -> void:
	_trail = trail * _clear_share(trail, collision_mask & ~Build.LAYER_WALK_AID)
	var local := global_transform.basis.inverse() * _trail
	body.position = local
	rig.position = local


## The share of `motion` that the body's capsule can go from where it is before it meets something on `mask`.
func _clear_share(motion: Vector3, mask: int) -> float:
	if motion.length() < 0.00001:
		return 1.0
	var shape := CapsuleShape3D.new()
	shape.radius = CAPSULE_RADIUS
	shape.height = CAPSULE_HEIGHT
	var q := PhysicsShapeQueryParameters3D.new()
	q.shape = shape
	q.transform = Transform3D(Basis(), global_position + Vector3(0, CAPSULE_HEIGHT * 0.5 + 0.05, 0))
	q.motion = motion
	q.collision_mask = mask
	q.exclude = [get_rid()]
	var safe := get_world_3d().direct_space_state.cast_motion(q)
	return float(safe[0]) if safe.size() > 0 else 1.0


## Used by the screenshot runner to place the player deterministically.
func place(pos: Vector3, yaw_deg: float, pitch_deg: float) -> void:
	global_position = pos
	rotation = Vector3(0, deg_to_rad(yaw_deg), 0)
	end_glide()
	rig.pitch = deg_to_rad(pitch_deg)
	rig.bob = Vector2.ZERO
	rig.snap()
	velocity = Vector3.ZERO
	_speed_smooth = 0.0
