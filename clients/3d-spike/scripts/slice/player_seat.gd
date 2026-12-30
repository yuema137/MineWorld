## The player's own seat (PR S34-f C5, SD-34f-5): aiming at a seat, E to sit, a movement key or E to stand, and the
## player's own body drawn seated -- all through what the world discloses and answers.
##
## - **Aiming.** Each depicted sit point of the drawn place gets a pick volume on `Build.LAYER_TARGET` (only the
##   targeting ray meets it) carrying meta `sit_point = <key>`: over the seat and the floor in front of it, from
##   the pelvis to the point's `at`, a person wide (`Player.CAPSULE_RADIUS`), from the floor to a person's width
##   above the seat. Nothing here measures how far the seat is or whether it is free (I-34f-1).
## - **E** on a sit point: S34-e's shared chain (`MineWorldSitChain.choose`) answers -- send the offered `sit`
##   as offered, or `walk-to` the point first (the server's `too_far_away` on the offer), then the newest offer
##   on arrival (`walk_ended`). Seated: E sends the offered `stand` (`chain.leave`).
## - **Moving while seated** (Q-S34f-5): the first movement key press sends the offered `stand` once; the body
##   does not move until an observation shows the player standing. Nothing is predicted. A `stand` that is refused, or
##   lost with the connection, leaves the player seated, and the next press asks again (#1071).
## - **The player's own body** is drawn seated only from the observer's disclosed `posture-state` (I-34f-2), on the
##   same pose the figures use (`SliceSeating.pose_of`), with the same recorded clips and the same `cut` rule
##   (`Human.seat_cut`, `SliceSeating.slide_of`). First it goes to the sit point and turns to the seat's facing, as
##   figures do (#930). From then until it has stood the body is held: the controller does not
##   move it, the link reports no `move` (a `move` would stand it on the server) and the correction rule is
##   suspended, because the drawn pelvis and the server's `at` differ on purpose (ARC-50). On standing the body is
##   put back where the world holds it and correction resumes from there.
## - **A far seat's walk** is the world's (`walk-to`, which the world walks a stride a world second, `ARC-391`; it is
##   over when the observer's own `walking` record is gone, `clients/protocol/ADOPTION.md` §4.2); the body is drawn
##   where each observation puts it.
class_name SlicePlayerSeat
extends Node

## A walk whose observations stop showing it is not followed blind.
const UNSEEN_PATIENCE_MS := 5000

var link: SliceLink
var chain := MineWorldSitChain.new(SliceIntents.SIT, SliceIntents.STAND)
## The point the observer is disclosed seated at and drawn seated on, or "".
var seated_point := ""
## "" standing, "approach" (going to the sit point and turning), "seated" (sitting down or seated), "rising" (the recorded
## getting-up playing).
var phase := ""
## Lines a scripted run reads (`SEATED`, `STOOD`, ...), also printed.
var log: Array[String] = []

var _picks: Node3D = null
var _picks_key := ""
## The request to stand that is under way (its token), or "": until it is answered, or the player stands, none is sent.
var _stand := ""
## The seat drawn: its depth (the recorded slide, `SliceSeating.slide_of`) and whether it is `cut` for this body.
var _depth := 0.0
var _cut := false
## Whether the body goes between the sit point and a `cut` seat as its pose changes (`HumanSeat.on_the_way`, #1221).
var _goes := false
## The seat being approached: { at (the pelvis point), point (the sit point), yaw, height }.
var _seat := {}
## Whether an observation has shown the player standing in a place with sit points: a sit after one is seen
## happening and plays the recorded clip; a player first seen seated is drawn seated at once (SD-34f-4's rule).
var _seen_standing := false
var _walking := false
var _walk_seen := false
var _unseen_since_ms := -1
var _settled_bound := false


## Whether the player's body is held by the seat (going to it, seated, or rising): no `move` report and no correction.
func holds() -> bool:
	return phase != ""


## Whether a paced walk to a seat is under way (the link reports no `move` while it lasts: a `move` ends it).
func walking() -> bool:
	return _walking


## E. Returns whether the seat handled it (else E is talk, as before).
func press_e(aim: Dictionary) -> bool:
	var obs: MineWorldObservation = link.client.latest if link.client != null else null
	if obs == null:
		return false
	if phase != "":
		_stand_once(obs)
		return true
	var point := String(aim.get("sit_point", ""))
	if point == "" or aim.get("kind", "") == "person":
		return false
	if chain.is_current_seat(obs, point):
		return true
	_log_line("sit %s" % point)
	_carry_out(chain.choose(obs, point))
	return true


## A movement key was pressed while the body is held (`Player.move_wished`): the offered `stand` goes once.
func move_wished() -> void:
	var obs: MineWorldObservation = link.client.latest if link.client != null else null
	if obs != null and phase in ["approach", "seated"]:
		_stand_once(obs)


## One observation of the observer's place (after the figures and the seating decision).
func observe(obs: MineWorldObservation) -> void:
	_rebuild_picks(obs)
	_follow(obs)
	var point := String(link.seating.seated.get(obs.observer(), ""))
	if MineWorldSitRule.disclosed_of(obs) == null:
		point = ""
	if point != "" and point != seated_point:
		_sit(obs, point)
	elif point == "" and seated_point != "":
		_rise()
	elif point == "" and phase == "":
		_seen_standing = true


## The world's answer to a request of this client: a `stand` that was not accepted leaves the player seated.
func answered(token: String, accepted: bool) -> void:
	if token == _stand and not accepted:
		_stand = ""


## The connection dropped: whether a `stand` under way arrived is unknown, so the next press asks again.
func connection_lost() -> void:
	_stand = ""


## Forget everything tied to a connection or a place (the link calls it on a place change).
func clear() -> void:
	chain.cancel()
	_walking = false
	if _picks != null:
		_picks.queue_free()
		_picks = null
	_picks_key = ""


## Sends what the chain answered; the token of the offer sent, or "".
func _carry_out(answer: Dictionary) -> String:
	if answer.has("submit"):
		var offer: Dictionary = answer["submit"]
		_log_line("SUBMIT %s %s" % [offer.get("action_type", ""), JSON.stringify(offer.get("payload", {}))])
		return link.intents.submit_offered(link.client, offer, link.actor_location())
	if answer.has("walk"):
		var walk: Dictionary = answer["walk"]
		var local: Dictionary = walk["local"]
		var to := {"place": {"place": {"entity": String(walk["place"]), "entity_type": "place"},
			"local": {"x": int(local.get("x", 0)), "y": int(local.get("y", 0)), "z": 0}, "facing": null}}
		_log_line("WALK %s" % JSON.stringify(local))
		if link.intents.walk_to(link.client, to) != "":
			_walking = true
			_walk_seen = false
			_unseen_since_ms = Time.get_ticks_msec()
		elif not link.client.is_seated():
			link.intents.unsent.emit({"action": SliceIntents.SIT, "target": "", "about": ""})
	return ""


## The walk to a seat, walked by the world (`ARC-391`): while the observer's own `walking` is disclosed it goes on;
## when it is gone the walk has ended and the chain sends the newest offer of the seat (one try).
func _follow(obs: MineWorldObservation) -> void:
	if not _walking:
		return
	var now := Time.get_ticks_msec()
	if not obs.own_component("walking").is_empty():
		_walk_seen = true
		_unseen_since_ms = -1
		return
	if _walk_seen:
		_walking = false
		_log_line("WALK_ENDED")
		_carry_out(chain.walk_ended(obs, true))
	elif _unseen_since_ms >= 0 and now - _unseen_since_ms >= UNSEEN_PATIENCE_MS:
		_walking = false
		chain.walk_ended(obs, false)



func _stand_once(obs: MineWorldObservation) -> void:
	if _stand == "":
		_stand = _carry_out(chain.leave(obs))


## The observer is disclosed seated at `point`: the body goes there and sits, by the same pose and clips as a figure. One
## first seen seated is drawn seated at once.
func _sit(obs: MineWorldObservation, point: String) -> void:
	var pose: Dictionary = link.seating.pose_of(MineWorldSitRule.tags_of(obs), MineWorldSitRule.disclosed_of(obs),
		point)
	var human := _human()
	if pose.is_empty() or human == null:
		return
	var here := obs.place()
	var seen_sitting := _seen_standing and phase == ""
	_seat = {
		"at": link.on_drawn_ground(link.layout.to_scene(here, {"x": pose["pelvis"].x, "y": pose["pelvis"].y})),
		"point": link.on_drawn_ground(link.layout.to_scene(here, {"x": pose["at"].x, "y": pose["at"].y})),
		# the body is turned PI inside the controller (`Player._make_body`): the controller faces the seat's facing
		"yaw": MineWorldSpace.yaw_to_3d_radians({"yaw": pose["facing"]}),
		"height": float(pose["seat_height_m"]),
	}
	_depth = SliceSeating.slide_of(pose)
	_cut = human.seat_cut(_seat["height"]) or _depth <= 0.0
	seated_point = point
	phase = "approach"
	_stand = ""
	chain.cancel()
	_walking = false
	link.player.hold()
	# the world has the person at the sit point already, and this observation's correction put the body there: it goes on
	# from where it is drawn
	link.player.global_position = link.player.drawn_at()
	link.player.end_glide()
	if not seen_sitting:
		_sit_down(false)


## One tick on the way to the seat: the body goes to the sit point as the keys walk it, while it turns to the seat's facing.
## Once the player has asked to stand, it goes no further, unless the world refuses that.
func _physics_process(delta: float) -> void:
	if phase != "approach":
		return
	var player := link.player
	var here := player.global_position
	var scale := maxi(1, player.time_scale)
	if _stand != "":
		player.body.follow(delta, 0.0, float(scale))
		return
	var to: Vector3 = _seat["point"]
	player.global_position = here.move_toward(to, minf(player.world_speed * scale, MineWorldKeyReports.fastest(delta)) * delta)
	player.turn_held(rotate_toward(player.held_yaw, _seat["yaw"], deg_to_rad(Player.TURN_DEG_PER_S) * scale * delta))
	player.body.follow(delta, player.global_position.distance_to(here) / delta, float(scale))
	if player.global_position.is_equal_approx(to) and is_zero_approx(angle_difference(player.held_yaw, _seat["yaw"])):
		_sit_down(true)


## On and off a `cut` seat the body goes with its pose (#1221), which changes every drawn frame.
func _process(_delta: float) -> void:
	var human := _human() if _goes else null
	if human != null:
		link.player.global_position = human.seat.on_the_way(_seat["point"], _seat["at"])


## The body sits on the seat, from its sit point by the recorded clip or in step with its pose; at once if nobody saw it stand.
func _sit_down(seen: bool) -> void:
	var player := link.player
	var human := _human()
	phase = "seated"
	_goes = seen and _cut
	player.global_position = _seat["point"] if _goes else _seat["at"]
	player.turn_held(_seat["yaw"])
	# a clip carries the body from the point and the node is on the seat at once; else the view goes with the node
	player.view_seat_from(_seat["point"] - _seat["at"] if seen and not _cut else Vector3.ZERO)
	_log_line("SEATED %s%s" % [seated_point, " CUT" if _cut else ""])
	_bind_settled(human)
	human.seat.waits_for_copy = false
	human.sit_on(_seat["height"], seen, 0.0 if _cut else _depth)


## The observer is no longer disclosed seated: the recorded getting-up clip, then the body is put where the world
## holds it and walking is the controller's again.
func _rise() -> void:
	var human := _human()
	seated_point = ""
	if human == null or not human.is_sitting():
		_release()
		return
	phase = "rising"
	_goes = _cut
	_log_line("STAND_UP")
	# a cut seat is left without a clip and still reports the end of standing (`Human.stand`)
	human.stand(true, 0.0 if _cut else _depth)


func _bind_settled(human: Human) -> void:
	if human.has_meta("player_seat_settled"):
		return
	human.set_meta("player_seat_settled", true)
	human.seat_settled.connect(_on_settled)


func _on_settled(which: String, _offset: Vector3) -> void:
	if which == "down":
		_log_line("SAT %s" % seated_point)
	elif which == "up" and phase == "rising":
		_release()


func _release() -> void:
	# the world stands a person up at the sit point. One that never got there goes on from where it is: its next `move`
	# says so. The others are put there, and exactly where the newest observation has them
	var sat := phase != "approach"
	if sat:
		link.player.global_position = _seat["point"]
	phase = ""
	_goes = false
	_stand = ""
	_seen_standing = true
	link.player.release_hold()
	_log_line("STOOD")
	if sat:
		link.adopt_server_position()
	else:
		link.keep_drawn_position()


func _human() -> Human:
	var npc := link.player.body if link.player != null else null
	return npc.body if npc != null else null


## One pick volume per depicted sit point of the drawn place, rebuilt when the place or its disclosure changes.
func _rebuild_picks(obs: MineWorldObservation) -> void:
	var here := obs.place()
	var disclosed: Variant = MineWorldSitRule.disclosed_of(obs)
	var key := "%s %s" % [here, JSON.stringify(disclosed)]
	if key == _picks_key:
		return
	_picks_key = key
	if _picks != null:
		_picks.queue_free()
		_picks = null
	if typeof(disclosed) != TYPE_ARRAY or not link.layout.is_drawn(here):
		return
	_picks = Node3D.new()
	_picks.name = "SitPicks"
	link.world_root.add_child(_picks)
	var tags := MineWorldSitRule.tags_of(obs)
	var r := Player.CAPSULE_RADIUS
	for p in disclosed:
		var point := String(p.get("key", ""))
		var pose: Dictionary = link.seating.pose_of(tags, disclosed, point)
		if pose.is_empty():
			continue
		var pelvis := link.on_drawn_ground(link.layout.to_scene(here, {"x": pose["pelvis"].x, "y": pose["pelvis"].y}))
		var front := link.on_drawn_ground(link.layout.to_scene(here, {"x": pose["at"].x, "y": pose["at"].y}))
		var height := float(pose["seat_height_m"])
		var along := Vector3(front.x - pelvis.x, 0.0, front.z - pelvis.z)
		var body := StaticBody3D.new()
		body.name = "Sit_" + point
		body.collision_layer = Build.LAYER_TARGET
		body.collision_mask = 0
		body.set_meta("sit_point", point)
		var shape := CollisionShape3D.new()
		var box := BoxShape3D.new()
		var length := along.length() + 2.0 * r
		box.size = Vector3(2.0 * r, height + 2.0 * r, length)
		shape.shape = box
		body.add_child(shape)
		_picks.add_child(body)
		body.global_position = (pelvis + front) * 0.5 + Vector3.UP * (height + 2.0 * r) * 0.5
		# the box's length along the pelvis-to-point line; a point over its pelvis faces as the seat does
		var dir := along.normalized() if along.length() > 0.001 \
			else Vector3.FORWARD.rotated(Vector3.UP, MineWorldSpace.yaw_to_3d_radians({"yaw": pose["facing"]}))
		body.global_basis = Basis.looking_at(dir, Vector3.UP)


func _log_line(line: String) -> void:
	log.append(line)
	print("[seat] %s" % line)
