## The slice's evidence harness for the modes that need a world: the slice
## connected to a real `mineworld server`, exactly as `./mineworld-slice --world`
## starts it (`ENGINEERING_RULES.md` sec.19).
##
##   --slice-link          the round trip: walk out, jog, jump, walk in, talk from
##                         the door and at the counter, watch the street
##   --slice-conversation  the same talk, captured from the player's own HUD
##   --slice-target        what the targeting ray picks, and what it must not:
##                         nobody through a wall (step-15 §19.3 T-1, T-3, T-4;
##                         §20.4 T-2', a wall within one place)
##
## It extends `SliceProbe` for its walking, capture and timing helpers, and adds
## nothing to it: the standalone modes stay there and these stay here, so S14's
## connected checks grow in a file of their own (step-15 F-S14-12, §19.4
## D-16a-5).
class_name SliceProbeWorld
extends SliceProbe

## The connected modes.
const WORLD_MODES := ["link", "conversation", "target", "settings", "controls", "cast", "station-walk",
	"observe"]
## Where on a perceived figure the probe aims, as a player aims at a face.
const HEAD_Y := 1.55
## The targeting rule before PR 16a (`slice_link.gd` at 47c81d1): the figure
## whose head lies within this cosine of the view's centre. Computed here only
## to show that the wall case would have gone the other way under it.
const CONE_COS := 0.80
## What the probe types into the talk line when a check needs a line said (PR 16g1: the 3D client has no
## fixed words any more). The same words 2D's checks type, so AC-13's payloads stay equal.
const SAID := "Hello! A coffee, please."


## Says `said` to the person the camera faces, the way a player does: E opens the talk line, the
## words are typed and Enter sends them (`MineWorldLineInput.type_and_send`). Returns the request's
## token, or "" when E opened no line (nobody in view).
func _say_facing(link: SliceLink, said: String) -> String:
	var line := slice.talk_line
	line.last_token = ""
	if link.ask_words_facing() == "" or not line.is_open():
		return ""
	line.line.type_and_send(said)
	return line.last_token


static func requested() -> bool:
	return requested_of(WORLD_MODES) != ""


## A scripted mode whose evidence is the player's own HUD, so the slice attaches
## it exactly as for a player (`SliceMain._hud`) rather than the probe making a
## copy of its wiring.
static func with_hud() -> bool:
	return requested_of(["conversation", "settings"]) != ""


func _modes() -> Array:
	return WORLD_MODES


func _run(mode: String) -> void:
	match mode:
		"link": await _link_check()
		"conversation": await _conversation_frames()
		"target": await _target_check()
		"settings": await _settings_check()
		"controls": await _controls_check()
		"cast": await _cast_frames()
		"station-walk": await _station_walk()
		"observe": await _observe_from_street()
		_: await super(mode)


# --- targeting (PR 16a) ---------------------------------------------------------

## Turn the body and pitch the view so the active camera's centre ray passes
## through `point`. The third-person cameras sit off the body, so the aim is
## refined over a few frames from where the camera actually is.
func _aim_at(point: Vector3) -> void:
	for i in range(4):
		var cam := player.get_viewport().get_camera_3d()
		var from := cam.global_position if cam != null else player.global_position
		var d := point - from
		player.rotation.y = atan2(-d.x, -d.z)
		player.rig.pitch = atan2(d.y, Vector2(d.x, d.z).length())
		await _hold(0.1)
	await _hold(0.2)


## What the ray says now, printed; returns the aim.
func _report_aim(link: SliceLink, what: String) -> Dictionary:
	var aim := SliceTargeting.aim(player.get_viewport())
	var who := String(aim["entity"])
	print("aim      %-34s -> %s  [first hit %s at %s]" % [what,
		("%s (%s)" % [link.display_label(who), who]) if who != "" else "nobody",
		aim["collider"] if aim["collider"] != "" else "-", aim["point"]])
	return aim


## The pre-16a cone's choice from the active camera (CONE_COS): the counterfactual.
func _cone_choice(link: SliceLink) -> String:
	var cam := player.get_viewport().get_camera_3d()
	var fwd := -cam.global_transform.basis.z
	var best := ""
	var best_dot := CONE_COS
	for id in link.figures:
		var to: Vector3 = (link.figures[id] as Node3D).global_position + Vector3(0, 1.4, 0) \
			- cam.global_position
		var d := fwd.dot(to.normalized())
		if d > best_dot:
			best_dot = d
			best = id
	return best


## How far each other figure's axis passes from the line of sight to `target`'s
## head, horizontally, and the capsule's half-width at the height the line
## crosses it: under that half-width the figure is in the way (R-16a-2).
func _clearances(link: SliceLink, target: String) -> void:
	var cam := player.get_viewport().get_camera_3d().global_position
	var head: Vector3 = (link.figures[target] as Node3D).global_position + Vector3.UP * HEAD_Y
	var dir := head - cam
	var flat := Vector2(dir.x, dir.z)
	for id in link.figures:
		if id == target:
			continue
		var p: Vector3 = (link.figures[id] as Node3D).global_position
		var rel := Vector2(p.x - cam.x, p.z - cam.z)
		var along := rel.dot(flat.normalized())
		if along <= 0.0 or along >= flat.length():
			continue
		var off := absf(rel.x * flat.normalized().y - rel.y * flat.normalized().x)
		var y := cam.y + dir.y * along / flat.length() - p.y
		var r := Player.CAPSULE_RADIUS
		var half := r
		var top := Player.CAPSULE_HEIGHT - r
		if y > top:
			half = sqrt(maxf(r * r - (y - top) * (y - top), 0.0))
		print("clear    %s (%s) beside the line to %s: axis %.3f m from it, capsule half-width %.3f m at y %.2f -> clearance %+.3f m"
			% [link.display_label(id), id, link.display_label(target), off, half, y, off - half])


## T-1 ... T-4 (step-15 §19.3): the ray targets what is visible and only that.
## Walked on the real controller against the real server, never teleported.
func _target_check() -> void:
	print("== step-15 §19.3 -- targeting is a ray ==\n")
	var link := slice.link
	var fails := 0
	if link == null:
		print("FAIL: no --server= given")
		return
	var waited := 0.0
	while waited < 10.0 and not link.has_first_view():
		await get_tree().process_frame
		waited += get_process_delta_time()
	await _hold(0.8)
	var barista := ""
	for id in link.client.latest.tagged("barista"):
		barista = id
	if barista == "" or not link.figures.has(barista):
		print("FAIL: no barista perceived")
		return
	player.set_camera(FP)
	var alice: Vector3 = (link.figures[barista] as Node3D).global_position

	# T-1: from the seat by the door, aimed at her head
	await _aim_at(alice + Vector3.UP * HEAD_Y)
	_clearances(link, barista)
	var a := _report_aim(link, "from the door, at her head")
	if a["entity"] != barista:
		fails += 1
		print("FAIL T-1: from the door the ray must meet the barista")
	var door := await _talk_to(link, barista)
	print("talk     from the door, %.2f m -> %s" % [door[1], door[0]])
	if door[0] != "rejected too_far_away" and door[0] != "refused too_far_away":
		fails += 1
		print("FAIL T-1: the talk is sent and the world answers too_far_away")
	# the counter as an occluder: aimed at her knees, the counter is in the way
	await _aim_at(alice + Vector3.UP * 0.5)
	a = _report_aim(link, "from the door, at her knees")
	if a["entity"] == barista:
		fails += 1
		print("FAIL T-1: the counter stands between the door and her knees")
	# at the counter, first person and third person rear
	await _to_counter(link, barista)
	await _hold(0.6)
	for m in [FP, REAR]:
		player.set_camera(m)
		await _aim_at(alice + Vector3.UP * HEAD_Y)
		a = _report_aim(link, "at the counter, %s" % player.rig.mode_name())
		if a["entity"] != barista:
			fails += 1
			print("FAIL T-1: at the counter the ray must meet the barista")
	player.set_camera(FP)

	# T-4: nothing -- aimed at the ceiling, E sends nothing
	await _aim_at(player.global_position + Vector3(0, 6.0, -0.5))
	a = _report_aim(link, "at the ceiling")
	var sent_before := link.answers.size()
	var tok := _say_facing(link, SAID)
	await _hold(1.0)
	print("talk     aimed at nothing -> token '%s', %d answers arrived" % [tok,
		link.answers.size() - sent_before])
	if a["entity"] != "" or tok != "" or link.answers.size() != sent_before:
		fails += 1
		print("FAIL T-4: aimed at nothing, nobody is targeted and nothing is sent")

	# out onto the street
	await _out_to_street(link)
	await _hold(1.0)
	print("street   body at %s, server place %s, %d people perceived" % [player.global_position,
		_where(link), link.figures.size()])
	var passer := ""
	for id in link.figures:
		passer = id
	if link.here != link.layout.street or passer == "":
		print("FAIL: no person perceived on the street")
		print("\n%d TARGET CHECKS FAILED" % (fails + 1))
		return
	var pp: Vector3 = (link.figures[passer] as Node3D).global_position

	# T-3: the positive control, from the pavement with a clear line
	await _aim_at(pp + Vector3.UP * HEAD_Y)
	a = _report_aim(link, "from the pavement")
	if a["entity"] != passer:
		fails += 1
		print("FAIL T-3: from the pavement the ray must meet %s" % passer)

	# T-2' (step-15 D-16c-9): a wall within one place. 16a's T-2 aimed through the
	# florist's wall at the street's passer-by; since S15 12d the florist is the
	# world's store, where the street's people are not perceived. The occluder is
	# a box the probe plants on the pavement across the line of sight to the same
	# person, on LAYER_WORLD as every scene wall, and removes after. (C1 chose it
	# over the retaining-wall nook: from the nook the line to the street's one
	# perceived person in the still world is over 30 m, past
	# SliceTargeting.RAY_LENGTH, so a ray that ignored walls would not have
	# reached that person either, and M16c-7 could not bite there.)
	pp = (link.figures[passer] as Node3D).global_position
	var eye := player.get_viewport().get_camera_3d().global_position
	var head := pp + Vector3.UP * HEAD_Y
	var mid := (eye + head) * 0.5
	var box := _plant_occluder(Vector3(mid.x, _anchor_sill().y + 1.5, mid.z), atan2(head.x - eye.x, head.z - eye.z))
	await _hold(0.3)
	await _aim_at(head)
	a = _report_aim(link, "across the planted wall")
	var cone := _cone_choice(link)
	print("cone     the pre-16a rule would have chosen: %s" % (cone if cone != "" else "nobody"))
	var first := String(a["collider"])
	if a["entity"] != "":
		fails += 1
		print("FAIL T-2': the ray targeted %s (%s) through the wall" % [link.display_label(a["entity"]),
			a["entity"]])
	if first != String(box.get_path()):
		fails += 1
		print("FAIL T-2': the first collider the ray meets must be the occluder %s, not %s"
			% [box.get_path(), first if first != "" else "nothing"])
	if cone != passer:
		fails += 1
		print("FAIL T-2': the case does not discriminate -- the cone would not have chosen %s" % passer)
	box.queue_free()
	await _hold(0.2)
	print("\n%s" % ("all target checks pass" if fails == 0 else "%d TARGET CHECKS FAILED" % fails))
	link.client.disconnect_from_world("probe done")
	await _hold(0.2)


# --- the connected modes, moved unchanged from slice_probe.gd -----------------



## C8, with S6's `move`: the slice against a real `mineworld server
## worlds/social-cafe`, walked on the real controller, never teleported.
## Pass: seated, on whichever seat the server gave (no seat is assumed); the body placed where the
## world says; out through the doorways from the seat's place onto the street, a jog along the
## pavement, two jumps, and in through the door of the depiction's first room -- with the
## server's place changing seat's place -> street -> room, no move refused, and the
## server's last view of the player equal to the last report, millimetre for
## millimetre; then a `talk` answered by the server.
func _link_check() -> void:
	if SliceWorlds.current is SlicePlainDepiction:
		await _passages_check()
		return
	var route: Array = SliceWorlds.current.viewpoints().get("probe_route", [])
	if not route.is_empty():
		await _route_check(route)
		return
	print("== VISUAL_SLICE.md sec.9 -- the slice as a MineWorld presentation ==\n")
	var link := slice.link
	var fails := 0
	if link == null:
		print("FAIL: no --server= given")
		return
	var waited := 0.0
	while waited < 10.0 and not link.has_first_view():
		await get_tree().process_frame
		waited += get_process_delta_time()
	if not link.client.is_seated():
		print("FAIL: not seated after 10 s")
		return
	print("seated   observer %s in place %s (%s); places known %s" % [link.client.observer,
		link.client.latest.place(), link.layout.drawn_as.get(link.here, "undrawn"), link.layout.drawn_as])
	print("body     at %s -- placed where the world says" % player.global_position)
	await _hold(0.5)
	# The walk starts wherever the server seated this player, and names no seat (F-RC-7): out to the
	# street from the seat's place, and back in to the room the depiction draws first (`_room(0)`),
	# each by the world's own doorways and its planned route round the furniture.
	var lay := link.layout
	var room := _first_room_place(lay)
	if not lay.is_drawn(link.here) or room == "":
		print("FAIL: the seat's place %s is not drawn, or no drawn room is bound (misses %s)"
			% [_where(link), JSON.stringify(lay.misses)])
		print("\n1 LINK CHECKS FAILED")
		link.client.disconnect_from_world("probe done")
		return

	# OUT: through the doorways from the seat's place onto the pavement
	if link.here != lay.street and not await _link_to_street(link):
		print("\n1 LINK CHECKS FAILED")
		link.client.disconnect_from_world("probe done")
		return
	await _hold(0.8)
	print("out      body at %s, slice place %s, server place %s" % [player.global_position,
		SliceWorld.place_at(slice.world, player.global_position), _where(link)])
	if link.here != lay.street:
		fails += 1
		print("FAIL: the server did not move the player onto the street")

	# JOG east along the pavement, and back; then jump on the spot and running
	Input.action_press("jog")
	player.rotation.y = -PI * 0.5
	await _walk_dist(6.0, 6.0)
	print("jog      body at %s after jogging east" % player.global_position)
	player.rotation.y = PI * 0.5
	await _walk_dist(6.0, 6.0)
	Input.action_release("jog")
	var j0 := player.jumps
	Input.action_press("jump")
	await _hold(0.05)
	Input.action_release("jump")
	await _hold(1.0)
	player.rotation.y = -PI * 0.5
	Input.action_press("move_forward")
	await _hold(0.3)
	Input.action_press("jump")
	await _hold(0.05)
	Input.action_release("jump")
	await _hold(0.8)
	Input.action_release("move_forward")
	await _hold(0.6)
	print("jump     %d jumps made (one standing, one running)" % (player.jumps - j0))
	if player.jumps - j0 < 2:
		fails += 1
		print("FAIL: the jumps did not happen")

	# IN: through the room's door, from wherever the jog ended on the pavement
	await _cross(link, room)
	await _hold(0.8)
	var tok := link.report_position()
	var sent: Dictionary = link.last_sent_local.duplicate()
	var t := 0.0
	while t < 3.0 and not _answered(link, tok):
		await get_tree().process_frame
		t += get_process_delta_time()
	await _hold(0.6)   # the next observation after the answer
	print("in       body at %s, server place %s" % [player.global_position, _where(link)])
	if link.here != room:
		fails += 1
		print("FAIL: the server did not move the player into %s" % room)

	# perceived people in the room, drawn where the world says. Inside the slice's room or not is
	# reported, not failed: the binding aligns the pack's doorway with the slice's, and the pack's café
	# is authored with its people west of where the slice's room begins (slice_link.gd, design sec.7b).
	for id in link.figures:
		var fp: Vector3 = (link.figures[id] as Node3D).global_position
		var inside := _inside_room(fp + Vector3(0, 0.5, 0))
		print("person   %s at %s  %s" % [id, fp, "inside the room" if inside
			else "outside the slice's room (recorded binding discrepancy)"])
	if link.figures.size() < 2:
		fails += 1
		print("FAIL: expected at least two other people perceived, got %d" % link.figures.size())

	print("places   the server's place, as observed: %s" % [link.place_changes])
	var moves := link.answers.filter(func(a): return a["action"] == SliceLink.MOVE_ACTION)
	var accepted := moves.filter(func(a): return a["result"] == "accepted").size()
	var refusals := moves.filter(func(a): return a["result"] != "accepted")
	print("move     %d reports, %d accepted, %d not" % [moves.size(), accepted, refusals.size()])
	for r in refusals:
		print("         NOT ACCEPTED: %s" % JSON.stringify(r))
	# How many facts the server stated per accepted move, from its own answers.
	# The answer names facts by EventId only (protocol revision 1 shows no event
	# bodies), so this counts them: a stride states presence's Arrived; a
	# crossing also states PersonEnteredPlace (`ARC-26`).
	var per_move := {}
	for m in moves:
		var d: Variant = m.get("detail")
		if typeof(d) != TYPE_DICTIONARY or not (d as Dictionary).has("accepted"):
			continue
		var n: int = (d["accepted"].get("events", []) as Array).size()
		per_move[n] = int(per_move.get(n, 0)) + 1
		if n > 1:
			print("facts    %d facts for the move to %s" % [n, JSON.stringify(m.get("sent"))])
	print("facts    moves by facts stated: %s" % [per_move])
	if accepted < 1 or not refusals.is_empty():
		fails += 1
		print("FAIL: every move during normal walking, jogging and jumping must be accepted")
	var seen: Variant = link.client.latest.self_location().get("local")
	print("position sent %s, server now says %s" % [sent, seen])
	if typeof(seen) != TYPE_DICTIONARY or int(seen.get("x", -1)) != int(sent["x"]) \
			or int(seen.get("y", -1)) != int(sent["y"]):
		fails += 1
		print("FAIL: the server's view of the player is not where the player reported")

	# TALK to whoever the world tags as the barista, by turning to face them:
	# first from just inside the door, where the world must refuse it, then from
	# the counter, reached on foot, where it must be accepted and answered.
	var barista := ""
	for id in link.client.latest.tagged("barista"):
		barista = id
	if barista == "" or not link.figures.has(barista):
		fails += 1
		print("FAIL: no barista perceived")
	else:
		var near_door := await _talk_to(link, barista)
		print("talk     from the door, %.2f m from %s -> %s" % [near_door[1], barista, near_door[0]])
		if near_door[0] != "rejected too_far_away" and near_door[0] != "refused too_far_away":
			fails += 1
			print("FAIL: talking from the door must be refused too_far_away")
		# to the counter on foot: east along the room's clear lane, then north to it
		var moves_before := link.answers.filter(
			func(a): return a["action"] == SliceLink.MOVE_ACTION).size()
		await _to_counter(link, barista)
		await _hold(0.8)
		var walked := link.answers.filter(func(a): return a["action"] == SliceLink.MOVE_ACTION)
		var walked_bad := walked.slice(moves_before).filter(func(a): return a["result"] != "accepted")
		print("counter  body at %s; %d moves on the way, %d not accepted"
			% [player.global_position, walked.size() - moves_before, walked_bad.size()])
		var heard_before := link.heard.size()
		var at_counter := await _talk_to(link, barista)
		print("talk     from the counter, %.2f m from %s -> %s" % [at_counter[1], barista, at_counter[0]])
		if not String(at_counter[0]).begins_with("accepted"):
			fails += 1
			print("FAIL: talking from the counter must be accepted")
		# the reply: what the barista said to this observer, as disclosed to it
		t = 0.0
		var reply := {}
		while t < 15.0 and reply.is_empty():
			for e in link.heard.slice(heard_before):
				if typeof(e.get("speaker")) == TYPE_DICTIONARY \
						and String(e["speaker"].get("entity", "")) == barista:
					reply = e
			await get_tree().process_frame
			t += get_process_delta_time()
		if reply.is_empty():
			fails += 1
			print("FAIL: no reply from %s within 15 s" % barista)
		else:
			print("reply    %s said %s (after %.1f s)" % [barista, JSON.stringify(reply.get("utterance")), t])
	# what the scene shows, in S12 13a's SHOWN form (step-15 D-16c-7), at the counter
	_print_shown(link)
	await _street_watch(link)
	print("\n%s" % ("all link checks pass" if fails == 0 else "%d LINK CHECKS FAILED" % fails))
	link.client.disconnect_from_world("probe done")
	await _hold(0.2)


## What the player reads when they talk, captured from the player's own HUD in a
## window: from the door (the world says too far away), then at the counter on
## foot (her answer, as a line of conversation). The probe's `--link` check saw
## the reply in data; this is the screen the operator reads it on.
func _conversation_frames() -> void:
	print("== the conversation, on screen ==\n")
	var link := slice.link
	if link == null:
		print("FAIL: no --server= given")
		return
	var waited := 0.0
	while waited < 10.0 and not link.has_first_view():
		await get_tree().process_frame
		waited += get_process_delta_time()
	await _hold(0.8)
	var barista := ""
	for id in link.client.latest.tagged("barista"):
		barista = id
	if barista == "" or not link.figures.has(barista):
		print("FAIL: no barista perceived")
		return
	player.set_camera(FP)
	# where everyone is, so a frame that differs from the last run can be traced
	# to who moved (`ARC-23`)
	for id in link.figures:
		print("person   %s (%s) at %s" % [id, link.display_label(id),
			(link.figures[id] as Node3D).global_position])
	print("body     at %s" % player.global_position)
	var near_door := await _talk_to(link, barista)
	await _settle(4)
	await _save("conversation_1_from_door")
	print("door     %.2f m -> %s; on screen: %s" % [near_door[1], near_door[0],
		slice.hud._toast.text])
	await _to_counter(link, barista)
	await _hold(0.8)
	print("counter  body at %s, %s at %s" % [player.global_position, link.display_label(barista),
		(link.figures[barista] as Node3D).global_position])
	var heard_before := link.heard.size()
	var t0 := Time.get_ticks_msec()
	var at_counter := await _talk_to(link, barista)
	var t := 0.0
	while t < 15.0 and link.heard.size() == heard_before:
		await get_tree().process_frame
		t += get_process_delta_time()
	var t_reply := Time.get_ticks_msec()
	# straight away: an unfocused capture window draws about a frame a second,
	# and the captions' hold is real seconds
	await _save("conversation_2_at_counter")
	var shown := slice.hud._caption.text if slice.hud._caption != null else ""
	print("counter  %.2f m -> %s; reply on screen %.1f s after pressing talk, captured %.1f s "
		% [at_counter[1], at_counter[0], (t_reply - t0) / 1000.0,
		(Time.get_ticks_msec() - t_reply) / 1000.0] + "after it; on screen:\n%s" % shown)
	# The same moment from beside the counter: the player's character and the
	# person she is talking to in one frame, the lines still up. A fixed camera,
	# because the rear boom puts her body between the camera and the barista.
	var ap: Vector3 = (link.figures[barista] as Node3D).global_position
	var mid := (player.global_position + ap) * 0.5 + Vector3(0, 1.15, 0)
	var cam := Camera3D.new()
	cam.fov = 60.0
	slice.add_child(cam)
	# from the east end of the counter: west of it stand Bob and the pastry case
	cam.look_at_from_position(mid + Vector3(1.85, 0.55, 1.45), mid)
	cam.make_current()
	# draw the body without a mode switch, whose toast would cover the caption
	player.body.visible = true
	await _save("conversation_3_at_counter_side")
	player.body.visible = false
	print("side     fixed camera at %s, the caption then: %d lines"
		% [cam.global_position, slice.hud._caption.text.count("\n") + 1])
	cam.queue_free()
	# no entity id on screen: the barista's id must not appear as a word
	var leaked := false
	for w in shown.split(" "):
		if w.strip_edges().trim_suffix(":") == barista or w.strip_edges() == link.client.observer:
			leaked = true
	print("\n%s" % ("conversation on screen, no ids" if not shown.is_empty() and not leaked
		else "CONVERSATION CHECK FAILED (empty caption or an id on screen)"))
	link.client.disconnect_from_world("probe done")
	await _hold(0.2)


## The town's other people walk the street between places this slice does not
## draw. Reported, not failed: where each street doorway the world discloses
## lands in this scene, and where figures appear and are lost while standing on
## the pavement. `--watch=<s>` sets how long (default 60).
func _street_watch(link: SliceLink) -> void:
	var secs := 60.0
	for a in OS.get_cmdline_user_args():
		if a.begins_with("--watch="):
			secs = float(a.substr(8))
	await _out_to_street(link)
	await _hold(1.0)
	print("\n-- the street's people, %.0f s on the pavement at %s, server place %s --"
		% [secs, player.global_position, _where(link)])
	var obs := link.client.latest
	var leads: Variant = obs.component(obs.place(), "passages").get("leads_to", [])
	if typeof(leads) == TYPE_ARRAY:
		for p in leads:
			var to := String(p.get("to", {}).get("entity", ""))
			var at := link.to_scene(link.layout.street, p.get("here"))
			var near := ""
			var best := INF
			for d in SliceDoors.rows:
				var dd := Vector2(at.x - d[0].x, at.z - d[0].z).length()
				if dd < best:
					best = dd
					near = "%s at %s" % [d[2], d[0]]
			print("doorway  to place %s: street frame %s -> scene %s; nearest drawn door %.2f m: %s"
				% [to, JSON.stringify(p.get("here")), at, best, near])
	var first := {}
	for id in link.figures:
		first[id] = (link.figures[id] as Node3D).global_position
	print("start    %d figures on the street: %s" % [first.size(), first])
	var wall0 := Time.get_ticks_msec()
	var t := 0.0
	while t < secs:
		await _hold(1.0)
		t += 1.0
	# simulated seconds against wall seconds: a slow headless loop shows here,
	# not as a silent stall
	print("watch    %.0f s simulated in %.1f s wall" % [secs, (Time.get_ticks_msec() - wall0) / 1000.0])
	var last := {}
	for id in link.figures:
		last[id] = (link.figures[id] as Node3D).global_position
	print("end      %d figures on the street: %s" % [last.size(), last])


## Face a perceived person and press talk, as a player would. Returns
## ["<result> <code>", distance in metres] -- the code is the server's.
##
## A check that passes on the wrong target is a defect (step-15 §20.0, A16c-14):
## the talk is sent only once the ray meets the person aimed at. Where another
## figure stands in the way, the probe steps across the line of sight first, as
## a player would, and says so; if no step clears it, nothing is sent, the
## result is "WRONG TARGET", and the calling check fails naming both people.
func _talk_to(link: SliceLink, id: String) -> Array:
	if not await _clear_aim(link, id):
		var met := link.facing_person()
		print("FAIL     the ray meets %s (%s), not %s (%s), the person aimed at"
			% [link.display_label(met) if met != "" else "nobody", met, link.display_label(id), id])
		var off: Vector3 = (link.figures[id] as Node3D).global_position - player.global_position
		return ["WRONG TARGET %s" % met, Vector2(off.x, off.z).length()]
	var to: Vector3 = (link.figures[id] as Node3D).global_position - player.global_position
	var tok := _say_facing(link, SAID)
	var t := 0.0
	while t < 4.0 and tok != "" and not _answered(link, tok):
		await get_tree().process_frame
		t += get_process_delta_time()
	var dist := Vector2(to.x, to.z).length()
	var ans := link.answers.filter(func(a): return a["token"] == tok)
	if ans.is_empty():
		return ["NO ANSWER", dist]
	var a: Dictionary = ans[0]
	var code := ""
	if a.has("code"):
		code = String(a["code"])
	elif typeof(a.get("detail")) == TYPE_DICTIONARY:
		var v: Variant = (a["detail"] as Dictionary).get(a["result"])
		code = String(v) if typeof(v) == TYPE_STRING else ""
	print("         %s" % JSON.stringify(a.get("detail", a)))
	return ["%s %s" % [a["result"], code], dist]


## The sidesteps tried, across the line of sight, before a talk is given up.
const ASIDE := [0.35, -0.35, 0.70, -0.70]


## Aim at `id`'s head; if the ray meets someone else, step aside until it meets
## `id`. Whether it now does.
func _clear_aim(link: SliceLink, id: String) -> bool:
	await _aim_at((link.figures[id] as Node3D).global_position + Vector3.UP * HEAD_Y)
	if link.facing_person() == id:
		return true
	var start := player.global_position
	var blocker := link.facing_person()
	for side in ASIDE:
		var at: Vector3 = (link.figures[id] as Node3D).global_position
		var d := at - start
		var across := Vector3(-d.z, 0.0, d.x).normalized()
		await _walk_to(start + across * side, 3.0)
		await _aim_at((link.figures[id] as Node3D).global_position + Vector3.UP * HEAD_Y)
		if link.facing_person() == id:
			print("aim      %s (%s) stood in the line of sight to %s (%s); stepped %.2f m aside, from %s to %s"
				% [link.display_label(blocker) if blocker != "" else "nothing", blocker,
				link.display_label(id), id, side, start, player.global_position])
			return true
	return false


## Walk the body to `goal` (millimetres in the place it stands in) by the route the world's own
## wayfinder plans round that place's walls and solids, as a player follows a planned path: a
## `walk-to`, then the waypoints the world discloses in `walking.next` (four at most), walked by the
## body, whose own `move` reports end the server's walk; asked again from where the body now is until
## the world discloses no more. A fixed scene path does not survive a place furnished later (the
## café's stools since ARC-307 stood on the old one), and a route the world plans does. With
## `round_people`, each leg also steps round the people standing on it (`_walk_round_people`).
func _route_to(link: SliceLink, goal: Dictionary, max_secs: float, round_people := false) -> void:
	var place := link.here
	var to := {"place": {"place": {"entity": place, "entity_type": "place"},
		"local": {"x": int(goal["x"]), "y": int(goal["y"]), "z": 0}, "facing": null}}
	for round in 6:
		var tok := link.intents.walk_to(link.client, to)
		var next: Array = []
		var waited := 0.0
		while tok != "" and waited < 4.0:
			await get_tree().process_frame
			waited += get_process_delta_time()
			var obs: MineWorldObservation = link.client.latest
			var walking: Dictionary = obs.component(link.client.observer, "walking") if obs != null else {}
			if not walking.is_empty():
				next = walking.get("next", [])
				break
			if _refused(link, tok):
				break
		for p in next:
			await _leg(link, link.to_scene(place, p), max_secs, round_people)
		if next.size() < 4:
			break
	await _leg(link, link.to_scene(place, goal), max_secs, round_people)


func _leg(link: SliceLink, to: Vector3, max_secs: float, round_people: bool) -> void:
	if round_people:
		await _walk_round_people(link, to, max_secs)
	else:
		await _walk_to(to, max_secs)


## Walk straight to the floor point `goal`, stepping round each person drawn standing on the way: a
## waypoint 1 m to their side, away from the line. People are bodies to the server too (`ARC-307`), so a
## stride into one stops short; the world's route plans round walls and solids, not round people.
func _walk_round_people(link: SliceLink, goal: Vector3, max_secs: float) -> void:
	var from := player.global_position
	var line := Vector3(goal.x - from.x, 0.0, goal.z - from.z)
	var length := line.length()
	var stops := []
	if length > 0.01:
		var dir := line / length
		var side := Vector3(-dir.z, 0.0, dir.x)
		for id in link.figures:
			var p := (link.figures[id] as Node3D).global_position
			var rel := Vector3(p.x - from.x, 0.0, p.z - from.z)
			var along := rel.dot(dir)
			var across := rel.dot(side)
			if along > 0.3 and along < length - 0.3 and absf(across) < 0.8:
				stops.append([along, Vector3(p.x, from.y, p.z) + side * (-1.0 if across > 0.0 else 1.0)])
	stops.sort_custom(func(a: Array, b: Array) -> bool: return a[0] < b[0])
	for s in stops:
		await _walk_to(s[1], max_secs)
	await _walk_to(goal, max_secs)


## To the counter, 1.85 m in front of `who` (the barista), by the world's route.
func _to_counter(link: SliceLink, who: String) -> void:
	var at: Vector3 = (link.figures[who] as Node3D).global_position
	await _route_to(link, link.to_world(link.here, Vector3(at.x, 0.0, at.z + 1.85)), 6.0)


## Out onto the street through the doorway the world discloses from here to it: by the world's
## route to the doorway's near point, then across to its far point and on, the way it faces.
func _out_to_street(link: SliceLink) -> void:
	var street := link.layout.street
	for p in link.layout.passages.get(link.here, []):
		if String(p["to"]) != street:
			continue
		await _route_to(link, p["here"], 6.0)
		var there := link.to_scene(street, p["there"])
		var d := there - player.global_position
		await _walk_to(there, 6.0)
		player.rotation.y = atan2(-d.x, -d.z)
		await _walk_dist(1.5, 4.0)
		return
	print("FAIL: the world discloses no doorway from %s to the street" % link.here)


## Whether the world answered `tok` with anything but an acceptance.
func _refused(link: SliceLink, tok: String) -> bool:
	for a in link.answers:
		if a["token"] == tok:
			return String(a.get("result", "")) != "accepted"
	return false


## Turn toward a floor point and walk until within 0.15 m of it, or `max_secs`.
func _walk_to(p: Vector3, max_secs: float) -> void:
	var d := p - player.global_position
	d.y = 0.0
	player.rotation.y = atan2(-d.x, -d.z)
	await _walk_dist(maxf(d.length() - 0.15, 0.0), max_secs)


# --- the settings menu (S20 SET-a) --------------------------------------------------

const MARKER := "qaa"
var _set_fails := 0


func _set_check(ok: bool, what: String, detail := "") -> void:
	if not ok:
		_set_fails += 1
	print("[%s] %s  %s" % ["PASS" if ok else "FAIL", what, detail])


## step-20 §7 in the connected slice: the settings in effect at the first frame (AC-SET-7), the
## render scale (AC-SET-11), two deterministic requests for the transcript (AC-SET-5), every UI text
## turning to the other language at once and back (AC-SET-1), the marker catalog (AC-SET-2, with
## `--marker`), and an open menu taking walking, looking and E (AC-SET-12).
func _settings_check() -> void:
	print("== S20 SET-a -- the settings menu in the connected slice ==\n")
	var link := slice.link
	if link == null:
		print("FAIL: no --server= given")
		return
	link.client.submitted_request.connect(func(token: String, request: Dictionary) -> void:
		print("REQUEST ", JSON.stringify({"token": token, "request": request})))
	var waited := 0.0
	while waited < 10.0 and not link.has_first_view():
		await get_tree().process_frame
		waited += get_process_delta_time()
	_set_check(link.client.is_seated(), "seated")
	print("EVIDENCE ", JSON.stringify({"first_frame": slice.first_frame}))
	var window := get_window()
	print("EVIDENCE ", JSON.stringify({"display": {"render_scale": window.scaling_3d_scale,
		"window": [window.size.x, window.size.y], "mode": window.mode}}))
	await _hold(0.5)
	# Two requests whose content does not depend on timing: the body where the world placed it, and
	# a line to whoever is perceived first, by id.
	link.report_position()
	var someone := ""
	for id in link.figures:
		someone = id if someone == "" or id < someone else someone
	if someone != "":
		link.intents.talk(link.client, someone, SAID,
			link._location(link.here, link.to_world(link.here, player.global_position)))
	# Long enough for an answer's toast to fade (ControlsHud: 1.6 s held, 0.6 s fading).
	await _hold(3.0)
	var menu: MineWorldSettingsMenu = slice.settings_menu
	menu.open()
	await _settle(3)
	var start := MineWorldText.language()
	var other := "en" if start == "zh_Hans" else "zh_Hans"
	var first := _ui_texts()
	await _settings_still("settings_%s_general" % start)
	MineWorldText.set_language(other)
	await _settle(3)
	var second := _ui_texts()
	await _settings_still("settings_%s_general" % other)
	menu._tabs.current_tab = 1
	await _settings_still("settings_%s_display" % other)
	menu._tabs.current_tab = 0
	# The HUD alone, in the same language: the menu's layer hidden, not closed (Close drops an
	# unapplied language, by design).
	menu.visible = false
	await _settings_still("hud_%s" % other)
	menu.visible = true
	await _settle(2)
	print("EVIDENCE ", JSON.stringify({"texts": {start: first.size(), other: second.size()}}))
	_compare_texts(first, second, start, other)
	MineWorldText.set_language(start)
	await _settle(3)
	_set_check(_masked(_ui_texts()) == _masked(first), "switching back reproduces every text exactly")
	if "--marker" in OS.get_cmdline_user_args():
		await _marker_texts()
	await _menu_takes_input(link)
	print("\n%s" % ("all settings checks pass" if _set_fails == 0 else "%d SETTINGS CHECKS FAILED" % _set_fails))
	link.client.leave_world()
	await _hold(0.5)


## A still, with `--stills=<dir>` (windowed): the menu or the HUD, for the operator's review (JPEG).
func _settings_still(name: String) -> void:
	var dir := ""
	for arg in OS.get_cmdline_user_args():
		if arg.begins_with("--stills="):
			dir = arg.substr(9)
	if dir == "":
		return
	await _settle(4)
	await RenderingServer.frame_post_draw
	DirAccess.make_dir_recursive_absolute(dir)
	var path := dir.path_join(name + ".jpg")
	var saved := get_viewport().get_texture().get_image().save_jpg(path, 0.85)
	print("EVIDENCE ", JSON.stringify({"still": path, "saved": saved == OK}))


func _compare_texts(first: PackedStringArray, second: PackedStringArray, a: String, b: String) -> void:
	var by_path := {}
	for line in second:
		by_path[line.get_slice("\t", 0)] = line.get_slice("\t", 1)
	var wrong := PackedStringArray()
	for line in first:
		var path := line.get_slice("\t", 0)
		var before := line.get_slice("\t", 1)
		var after: String = by_path.get(path, "")
		print("EVIDENCE ", JSON.stringify({"text": {"path": path, a: before, b: after}}))
		var chinese := after if b == "zh_Hans" else before
		if after == before or not MineWorldText.has_cjk(chinese):
			wrong.append("%s: \"%s\" → \"%s\"" % [path, before, after])
	_set_check(first.size() >= 30 and first.size() == second.size() and wrong.is_empty(),
		"every UI text turns from %s to %s at once" % [a, b], "%d texts; %s" % [first.size(), " | ".join(wrong)])


func _marker_texts() -> void:
	var english := TranslationServer.get_translation_object("en")
	var marked := Translation.new()
	marked.locale = MARKER
	for key in english.get_message_list():
		if key != "":
			marked.add_message(key, "⟦%s⟧" % String(english.get_message(key)))
	TranslationServer.add_translation(marked)
	var start := MineWorldText.language()
	MineWorldText.set_language(MARKER)
	await _settle(3)
	var unmarked := PackedStringArray()
	for line in _ui_texts():
		if not line.contains("⟦"):
			unmarked.append(line)
	_set_check(unmarked.is_empty(), "under the marker catalog every UI text comes from a catalog", " | ".join(unmarked))
	MineWorldText.set_language(start)
	TranslationServer.remove_translation(marked)
	await _settle(2)


## AC-SET-12 as a player meets it: looking and walking enabled as in play, then the menu opens; two
## seconds of W, mouse motion and E ask for nothing and do not turn the camera.
func _menu_takes_input(link: SliceLink) -> void:
	var menu: MineWorldSettingsMenu = slice.settings_menu
	menu.close()
	player.scripted_look = false
	player.ignore_mouse_look = false
	player.look_enabled = true
	menu.open()
	await _settle(2)
	var asked := [0]
	var count := func(_t: String, _r: Dictionary) -> void: asked[0] += 1
	link.client.submitted_request.connect(count)
	var yaw := player.rotation.y
	var pitch: float = player.rig.pitch
	var at := player.global_position
	Input.action_press("move_forward")
	for i in 20:
		var motion := InputEventMouseMotion.new()
		motion.relative = Vector2(40, 12)
		Input.parse_input_event(motion)
		await _hold(0.1)
	Input.action_release("move_forward")
	var press := InputEventKey.new()
	press.physical_keycode = KEY_E
	press.pressed = true
	Input.parse_input_event(press)
	await _hold(0.5)
	link.client.submitted_request.disconnect(count)
	print("EVIDENCE ", JSON.stringify({"menu_input": {"requests": asked[0], "yaw": [yaw, player.rotation.y],
		"pitch": [pitch, player.rig.pitch], "moved_m": at.distance_to(player.global_position)}}))
	_set_check(asked[0] == 0 and is_equal_approx(yaw, player.rotation.y) and is_equal_approx(pitch, player.rig.pitch)
		and at.distance_to(player.global_position) < 0.05, "an open menu takes gameplay input",
		"%d requests while open" % asked[0])
	menu.close()


## One scripted look: `counts` mouse counts, given to the player's look in ten steps, measured as the yaw and
## pitch change. Real OS cursor motion is kept out (the base probe's `ignore_mouse_look`), so the measurement is
## the scripted motion alone; the event routing that calls the same `look()` is covered by the menu walk.
func _look_by(counts: Vector2) -> Vector2:
	var yaw: float = player.rotation.y
	var pitch: float = player.rig.pitch
	for i in 10:
		player.look(counts / 10.0)
		await get_tree().process_frame
	return Vector2(player.rotation.y - yaw, player.rig.pitch - pitch)


## The expected look of 100 counts at `percent` with or without inversion: 100 × 0.0016 × scale, the pitch sign
## flipped by inversion (SET-b AC-SETb-1, AC-SETb-2). The default run's yaw and pitch are the accepted look.
static func _expected_look(percent: int, invert: bool) -> Vector2:
	var magnitude := 100.0 * 0.0016 * (percent / 100.0)
	return Vector2(-magnitude, -magnitude * (-1.0 if invert else 1.0))


static func _near(got: float, want: float) -> bool:
	return absf(got - want) <= absf(want) * 0.01 + 0.000001


## Applies a sensitivity and inversion through the menu's own Apply, as a player does, then closes the menu.
func _apply_input(menu: MineWorldSettingsMenu, percent: int, invert: bool) -> void:
	menu.open()
	var tab := menu._tabs.get_child(2) as MineWorldControlsTab
	tab._on_sensitivity(MineWorldSettings.MOUSE_SENSITIVITIES.find(percent))
	tab._on_invert(0 if invert else 1)
	menu.apply()
	menu.close()
	await _settle(2)


func _look_check(label: String, percent: int, invert: bool) -> void:
	var got_yaw := await _look_by(Vector2(100, 0))
	var got_pitch := await _look_by(Vector2(0, 100))
	var want := _expected_look(percent, invert)
	print("EVIDENCE ", JSON.stringify({"look": {"step": label, "percent": percent, "invert_y": invert,
		"yaw": [got_yaw.x, want.x], "pitch": [got_pitch.y, want.y]}}))
	_set_check(_near(got_yaw.x, want.x) and _near(got_pitch.y, want.y), "the look at %s matches its setting" % label,
		"yaw %.5f want %.5f; pitch %.5f want %.5f" % [got_yaw.x, want.x, got_pitch.y, want.y])


## SET-b (`clients/shared/SETTINGS.md` §7.1): the Controls tab and the 3D look, connected. Without `--sweep` it
## measures the look the run started with (the planted or saved values). With `--sweep` it applies each value
## through the menu's Apply, measures it, and leaves the last one (200 %, inverted) saved to the file in use.
## The key map, the file's keys and the request transcript (AC-SETb-3, -4, -6) are printed alongside.
func _controls_check() -> void:
	print("== S20 SET-b -- the Controls tab and mouse look in the connected slice ==\n")
	var link := slice.link
	if link == null:
		print("FAIL: no --server= given")
		return
	link.client.submitted_request.connect(func(token: String, request: Dictionary) -> void:
		print("REQUEST ", JSON.stringify({"token": token, "request": request})))
	var waited := 0.0
	while waited < 10.0 and not link.has_first_view():
		await get_tree().process_frame
		waited += get_process_delta_time()
	_set_check(link.client.is_seated(), "seated")
	print("EVIDENCE ", JSON.stringify({"first_frame": slice.first_frame}))
	link.report_position()
	await _hold(0.5)
	var menu: MineWorldSettingsMenu = slice.settings_menu
	player.look_enabled = false
	player.scripted_look = true
	if "--sweep" in OS.get_cmdline_user_args():
		await _apply_input(menu, 50, false)
		await _look_check("apply_low", 50, false)
		await _apply_input(menu, 100, false)
		await _look_check("apply_default", 100, false)
		await _apply_input(menu, 100, true)
		await _look_check("apply_default_inverted", 100, true)
		await _apply_input(menu, 200, false)
		await _look_check("apply_high", 200, false)
		await _apply_input(menu, 200, true)
		await _look_check("apply_high_inverted", 200, true)
	else:
		var percent := roundi(player.look_scale * 100.0)
		await _look_check("loaded", percent, player.invert_look_y)
	_controls_keymap(menu)
	var store := menu.store
	if store.path != "":
		var config := ConfigFile.new()
		config.load(store.absolute_path())
		var keys := config.get_section_keys("input")
		print("EVIDENCE ", JSON.stringify({"file": {"sections": config.get_sections(), "input": keys}}))
		var only_two := keys.size() <= 2
		for key in keys:
			only_two = only_two and (key == "mouse_sensitivity" or key == "invert_y")
		_set_check(only_two, "the file holds only the two [input] keys", str(keys))
	menu._tabs.current_tab = 2
	await _menu_takes_input(link)
	print("\n%s" % ("all controls checks pass" if _set_fails == 0 else "%d CONTROLS CHECKS FAILED" % _set_fails))
	link.client.leave_world()
	await _hold(0.5)


## The key map the tab shows, against the bindings: each row's shown keys equal the InputMap keys of its action
## (AC-SETb-4); printed as EVIDENCE for the record.
func _controls_keymap(menu: MineWorldSettingsMenu) -> void:
	var tab := menu._tabs.get_child(2) as MineWorldControlsTab
	var shown := []
	var bound := []
	for i in SliceMain.KEY_MAP.size():
		var pair: Array = SliceMain.KEY_MAP[i]
		var physical := PackedInt32Array()
		for event in InputMap.action_get_events(pair[0]):
			if event is InputEventKey:
				var key := event as InputEventKey
				physical.append(key.physical_keycode if key.physical_keycode != KEY_NONE else key.keycode)
		var names := PackedStringArray()
		for code in physical:
			var label := DisplayServer.keyboard_get_label_from_physical(code)
			names.append(OS.get_keycode_string(label if label != KEY_NONE else code))
		bound.append([pair[0], ", ".join(names)])
		shown.append([tab._map_cells[2 * i].text, tab._map_cells[2 * i + 1].text])
	print("EVIDENCE ", JSON.stringify({"keymap": {"bound": bound, "shown": shown}}))
	var equal := true
	for i in bound.size():
		equal = equal and shown[i][1] == bound[i][1]
	_set_check(equal and shown.size() == SliceMain.KEY_MAP.size(), "the key map shows the bindings the client uses",
		str(shown))


## Every UI text of the slice: the HUD and the menu, tab by tab; the language list (each language names
## itself) and the live frame-rate reading are left out.
func _ui_texts() -> PackedStringArray:
	var menu: MineWorldSettingsMenu = slice.settings_menu
	var skip := [str(menu._language.get_path()), str(menu._fps_value.get_path())]
	var out := PackedStringArray()
	var current := menu._tabs.current_tab
	for tab in menu._tabs.get_tab_count():
		menu._tabs.current_tab = tab
		for line in MineWorldText.visible_ui_texts(slice):
			var path := line.get_slice("\t", 0)
			if not skip.any(func(s: String) -> bool: return path.begins_with(s)) and not out.has(line):
				out.append(line)
	menu._tabs.current_tab = current
	return out


static func _masked(lines: PackedStringArray) -> PackedStringArray:
	var out := PackedStringArray()
	var digits := RegEx.create_from_string("[0-9]+")
	for line in lines:
		out.append(digits.sub(line, "#", true))
	return out


## A wall 3 m wide, 3 m high and 0.2 m thick, standing on the pavement at
## `centre`, turned so its face is across the direction `yaw` (T-2').
func _plant_occluder(centre: Vector3, yaw: float) -> StaticBody3D:
	var body := StaticBody3D.new()
	body.name = "PlantedOccluder"
	body.collision_layer = Build.LAYER_WORLD
	body.collision_mask = 0
	var cs := CollisionShape3D.new()
	var shape := BoxShape3D.new()
	shape.size = Vector3(3.0, 3.0, 0.2)
	cs.shape = shape
	body.add_child(cs)
	slice.world.add_child(body)
	body.global_transform = Transform3D(Basis(Vector3.UP, yaw), centre)
	print("occluder planted at %s, facing yaw %.2f rad" % [centre, yaw])
	return body


## What the scene shows of the world, as one `SHOWN <json>` line (step-15 D-16c-7):
## S12 13a's keys and meanings, read back from the drawn scene. Returns the report.
func _print_shown(link: SliceLink) -> Dictionary:
	var report := link.shown()
	report["affordances"] = _menu_reports(link)
	print("SHOWN ", JSON.stringify(report))
	return report


## The offers each menu would list -- your own (B), then each drawn person's (Tab) -- in the server's
## order with the server's verdict: `SHOWN`'s `affordances` (PR 16e, `clients/protocol/ADOPTION.md`
## §7). Labels and `enabled` are presentation and left out.
func _menu_reports(link: SliceLink) -> Array:
	var out := []
	var menu: SliceOfferMenu = slice.offer_menu
	var obs := link.client.latest if link.client != null else null
	if menu == null or obs == null:
		return out
	var subjects := [link.client.observer]
	subjects.append_array(link.figures.keys())
	for subject in subjects:
		for entry in menu.entries_for(obs, subject):
			out.append({"subject": subject, "action_type": entry["action_type"], "target": entry["target"],
				"about": entry["about"], "complete": entry["complete"], "available": entry["available"],
				"reason": entry["reason"]})
	return out


## The server's place for the body, as an id and how the scene draws it.
static func _where(link: SliceLink) -> String:
	return "%s (%s)" % [link.here, link.layout.drawn_as.get(link.here, "undrawn")]


func _answered(link: SliceLink, tok: String) -> bool:
	for a in link.answers:
		if a["token"] == tok:
			return true
	return false


## `--slice-cast` (PR S26-c1): every perceived person drawn as the body the cast binding resolved from
## their disclosed look, one fixed close frame each, then the room. Prints each figure's look, character
## and the scene its body instantiated, so a frame is traced to the manifest that drew it (`ARC-23`).
func _cast_frames() -> void:
	print("== the cast, as the world discloses it ==\n")
	var link := slice.link
	if link == null:
		print("FAIL: no --server= given")
		return
	var waited := 0.0
	while waited < 10.0 and not link.has_first_view():
		await get_tree().process_frame
		waited += get_process_delta_time()
	await _hold(1.5)
	var cam := Camera3D.new()
	cam.fov = 40.0
	slice.add_child(cam)
	cam.make_current()
	var centre := Vector3.ZERO
	var drawn := 0
	for id in link.figures:
		var n := link.figures[id] as NPC
		if n == null:
			continue
		var scene_file := n.body._inst.scene_file_path.get_file() if n.body._inst != null else "?"
		print("person   %s (%s) look %s character %s body %s at %s" % [id, link.display_label(id),
			n.get_meta("look", ""), n.get_meta("character", ""), scene_file, n.global_position])
		var p := n.global_position
		centre += p
		drawn += 1
		# from where the player stands, at eye height and 1.8 m short of the person, so the counter
		# and the pastry case do not come between
		var flat := Vector3(player.global_position.x - p.x, 0.0, player.global_position.z - p.z)
		var toward := flat.normalized() if flat.length() > 0.1 else n.global_transform.basis.z
		cam.look_at_from_position(p + toward * 1.8 + Vector3(0.0, 1.55, 0.0), p + Vector3(0, 1.15, 0))
		await _settle(4)
		await _save("cast_%s" % id)
	# the player's own body, from in front of it
	player.body.visible = true
	var me := player.global_position
	var ahead := -player.global_transform.basis.z
	cam.look_at_from_position(me + ahead * 2.2 + Vector3(0.0, 1.5, 0.0), me + Vector3(0, 1.0, 0))
	await _settle(4)
	await _save("cast_player")
	if drawn > 0:
		# the room as the player sees it, the player's body in the near corner
		centre /= drawn
		# from inside the front room, where the conversation probe walks to (`_conversation_frames`)
		var eye := Vector3(8.16, 1.9, -9.9)
		cam.fov = 62.0
		cam.look_at_from_position(eye, centre + Vector3(0, 0.9, 0))
		await _settle(4)
		await _save("cast_room")
	player.body.visible = false
	print("player   look %s wears %s" % [link.client.latest.look(link.client.observer),
		player.slot.describe() if player.slot != null else "?"])
	print("\n%s" % ("cast frames: %d people" % drawn if drawn > 0 else "CAST CHECK FAILED (nobody perceived)"))
	cam.queue_free()
	link.client.disconnect_from_world("probe done")
	await _hold(0.2)


# --- a depiction's probe route (S33-c, AC-c-3, AC-c-4) ------------------------------------------

## `--slice-link` for a depiction that names a probe route (`SliceDepiction.viewpoints().probe_route`):
## any world, walked on the real controller against a real server, never teleported. Each step names
## a depiction entry by its tags; the probe walks to the door of the place bound to it and through it.
## Pass: seated in a drawn place; the server's place changes at every doorway of the route; every move
## accepted; the server's view of the body where it was last reported; every place the street
## discloses bound (SHOWN, with the misses named); and the world's people drawn by the cast binding.
func _route_check(route: Array) -> void:
	print("== S33-c -- the depiction's probe route, against the server ==\n")
	var link := slice.link
	if link == null:
		print("FAIL: no --server= given")
		return
	var waited := 0.0
	while waited < 10.0 and (not link.client.is_seated() or link.here == "" or link._reconcile):
		await get_tree().process_frame
		waited += get_process_delta_time()
	if not link.client.is_seated():
		print("FAIL: not seated after 10 s")
		return
	await _hold(0.8)
	var lay := link.layout
	var fails := 0
	print("seated   observer %s in %s; the anchor %s, the street %s" % [link.client.observer, _where(link),
		lay.anchor, lay.street])
	var cast := {}
	_people(link, cast)
	if not lay.is_drawn(link.here):
		fails += 1
		print("FAIL: the seat's place is not drawn by this depiction (misses %s)" % JSON.stringify(lay.misses))
	else:
		for step in route:
			var tags := _step_tags(step)
			var target := _place_of_entry(lay, tags)
			if target == "":
				fails += 1
				print("FAIL: no bound place is drawn as the entry tagged %s; misses %s"
					% [",".join(tags), JSON.stringify(lay.misses)])
				break
			if target != link.here:
				var ok: bool = await _cross(link, target)
				print("cross    to the entry tagged %s: body at %s, server place %s"
					% [",".join(tags), player.global_position, _where(link)])
				if not ok:
					fails += 1
					print("FAIL: the server did not move the player into %s" % target)
					break
				_people(link, cast)
				fails += _fixture_check(link)
			if step is Dictionary:
				fails += await _to_route_point(link, tags, step["at_mm"])
	print("places   the server's place, as observed: %s" % [link.place_changes])
	var moves := link.answers.filter(func(a): return a["action"] == SliceLink.MOVE_ACTION)
	var refusals := moves.filter(func(a): return a["result"] != "accepted")
	print("move     %d reports, %d accepted, %d not" % [moves.size(), moves.size() - refusals.size(),
		refusals.size()])
	for r in refusals:
		print("         NOT ACCEPTED: %s" % JSON.stringify(r))
	if moves.is_empty() or not refusals.is_empty():
		fails += 1
		print("FAIL: every move along the route must be accepted")
	var tok := link.report_position()
	var sent: Dictionary = link.last_sent_local.duplicate()
	var t := 0.0
	while t < 3.0 and not _answered(link, tok):
		await get_tree().process_frame
		t += get_process_delta_time()
	await _hold(0.6)
	var seen: Variant = link.client.latest.self_location().get("local")
	print("position sent %s, server now says %s" % [sent, seen])
	if typeof(seen) != TYPE_DICTIONARY or int(seen.get("x", -1)) != int(sent["x"]) \
			or int(seen.get("y", -1)) != int(sent["y"]):
		fails += 1
		print("FAIL: the server's view of the player is not where the player reported")
	# every place the street discloses is bound, or named as a miss
	for p in lay.passages.get(lay.street, []):
		if not lay.drawn_as.has(p["to"]):
			fails += 1
			print("FAIL: the street's doorway to %s binds nothing: %s" % [p["to"],
				JSON.stringify(lay.misses.get(p["to"], {}))])
	print("bound    %s" % JSON.stringify(lay.drawn_as))
	_print_shown(link)
	print("cast     %d people drawn by the cast binding along the route: %s" % [cast.size(),
		JSON.stringify(cast)])
	if cast.is_empty():
		fails += 1
		print("FAIL: nobody was drawn as a cast character along the route")
	fails += _people_check(link, cast)
	print("\n%s" % ("all link checks pass" if fails == 0 else "%d LINK CHECKS FAILED" % fails))
	link.client.disconnect_from_world("probe done")
	await _hold(0.2)


## Every station fixture standing in the observer's place shows what this observation disclosed
## (`ARC-108`; S33-e AC-e-3): the board's text, the window's and the kiosk's state and the clock's hands,
## from `MineWorldStationState` and `MineWorldStationClock` over the same observation -- never from a
## world's name. Returns the failures.
func _fixture_check(link: SliceLink) -> int:
	var obs := link.client.latest
	var want := MineWorldStationState.of(obs)
	var hands := MineWorldStationClock.from_observation(obs) >= 0
	var fails := 0
	for r in StationFixtures.rows():
		var place := String(r["place"])
		if place == "":
			place = link.layout.place_of_volume(String(r["volume"]))
		if place != link.here:
			continue
		var expect := ""
		match String(r["fixture"]):
			"board":
				expect = StationPieces.board_text(want["board"])
			"window", "kiosk":
				expect = String(want[r["fixture"]])
			"clock":
				expect = "hands" if hands else "no hands"
		var ok := String(r["shows"]) == expect
		print("fixture  %s in %s shows %s" % [r["fixture"], place, String(r["shows"]).replace("\n", " / ")])
		if not ok:
			fails += 1
			print("FAIL: the %s in %s shows %s; the disclosure says %s%s" % [r["fixture"], place, r["shows"], expect,
				" (station.window_closed)" if r["fixture"] == "window" else ""])
	return fails


## `--slice-station-walk` (S29-d AC-d-3): from the seat, out to the street, along the depiction's
## `station_walk` points and in through the station's arch, on the real controller against a real server.
## Pass: the server's place changes to the place bound to the station's main entry, drawn as a room with
## the entry's tags; every move accepted; every doorway that place discloses bound (none a miss).
func _station_walk() -> void:
	print("== S29-d -- the walk into the station, against the server ==\n")
	var link := slice.link
	var walk: Dictionary = SliceWorlds.current.viewpoints().get("station_walk", {})
	if link == null or walk.is_empty():
		print("FAIL: no --server= given, or this depiction draws no station\n\n1 STATION CHECKS FAILED")
		return
	var waited := 0.0
	while waited < 10.0 and (not link.client.is_seated() or link.here == "" or link._reconcile):
		await get_tree().process_frame
		waited += get_process_delta_time()
	await _hold(0.8)
	var lay := link.layout
	var fails := 0
	print("seated   in %s; the street %s" % [_where(link), lay.street])
	if link.here != lay.street and not await _cross(link, lay.street):
		fails += 1
		print("FAIL: could not step out onto the street")
	for p in walk["via"]:
		await _walk_to(p, 60.0)
	var target := _place_of_entry(lay, walk["tags"])
	if target == "":
		fails += 1
		print("FAIL: no bound place is drawn as the entry tagged %s; misses %s"
			% [",".join(walk["tags"]), JSON.stringify(lay.misses)])
	else:
		var d: Array = lay.depiction.doors()[lay.doors[target]]
		var outp := SliceLayout.out_point(d)
		var inp := SliceLayout.in_point(d)
		var outward := Vector3(outp.x - inp.x, 0.0, outp.z - inp.z).normalized()
		await _walk_to(outp + outward * 0.8, 20.0)
		await _walk_to(outp, 4.0)
		await _walk_to(inp - outward * 1.5, 6.0)
		var t := 0.0
		while t < 3.0 and link.here != target:
			await get_tree().process_frame
			t += get_process_delta_time()
		await _hold(0.8)
		print("station  body at %s; the server's place %s, drawn as %s, tags %s" % [player.global_position,
			_where(link), lay.drawn_as.get(target, "undrawn"), lay.tags.get(target, [])])
		if link.here != target or lay.drawn_as.get(target, "") != SliceLayout.ROOM:
			fails += 1
			print("FAIL: the server did not move the player into the station, drawn as a room")
		for tg in walk["tags"]:
			if not (tg in lay.tags.get(target, [])):
				fails += 1
				print("FAIL: the station's place does not carry the tag %s" % tg)
		for p in lay.passages.get(target, []):
			if not lay.drawn_as.has(p["to"]):
				fails += 1
				print("FAIL: the station's doorway to %s binds nothing: %s" % [p["to"],
					JSON.stringify(lay.misses.get(p["to"], {}))])
	print("places   the server's place, as observed: %s" % [link.place_changes])
	var moves := link.answers.filter(func(a): return a["action"] == SliceLink.MOVE_ACTION)
	var refusals := moves.filter(func(a): return a["result"] != "accepted")
	print("move     %d reports, %d accepted, %d not" % [moves.size(), moves.size() - refusals.size(),
		refusals.size()])
	if moves.is_empty() or not refusals.is_empty():
		fails += 1
		print("FAIL: every move along the walk must be accepted")
	print("bound    %s" % JSON.stringify(lay.drawn_as))
	print("misses   %s" % JSON.stringify(lay.misses))
	_print_shown(link)
	print("\n%s" % ("all station checks pass" if fails == 0 else "%d STATION CHECKS FAILED" % fails))
	link.client.disconnect_from_world("probe done")
	await _hold(0.2)


# --- an observer on the street (S33-i, ARC-175) ----------------------------------------------------

## `--slice-observe`: the seat walks out onto the depiction's street through its own door, on the real
## controller, as a player would; prints `OBSERVE READY {"place": …}` and stands there, drawing whoever the
## world shows, until the file `--observe-until=<path>` exists or `--watch=<s>` (default 300) has passed;
## then `OBSERVE DONE`. What it drew is in `--observe-log=` (`SliceLink._log_drawn`). It names no place.
## With `--observe-here` (PR S34-f C4) it stays in the seat's own place instead, standing where it was seated.
func _observe_from_street() -> void:
	print("== S33-i -- an observer on the street ==\n")
	var link := slice.link
	if link == null:
		print("FAIL: no --server= given\n\nOBSERVE FAILED")
		return
	var waited := 0.0
	while waited < 20.0 and (not link.client.is_seated() or link.here == "" or link._reconcile):
		await get_tree().process_frame
		waited += get_process_delta_time()
	await _hold(0.8)
	var street := link.here if "--observe-here" in OS.get_cmdline_user_args() else link.layout.street
	if street == "" or (link.here != street and not await _cross(link, street)):
		_exit_code = 1
		print("FAIL: could not step out onto the street (%s); in %s\n\nOBSERVE FAILED" % [street, link.here])
		return
	print("OBSERVE READY %s" % JSON.stringify({"place": link.here}))
	var until := ""
	var limit := 300.0
	for a in OS.get_cmdline_user_args():
		if a.begins_with("--observe-until="):
			until = a.substr(16)
		elif a.begins_with("--watch="):
			limit = float(a.substr(8))
	var t := 0.0
	while t < limit and not (until != "" and FileAccess.file_exists(until)):
		await _hold(0.25)
		t += 0.25
	print("places   the server's place, as observed: %s" % [link.place_changes])
	print("OBSERVE DONE")
	link.client.disconnect_from_world("probe done")
	await _hold(0.2)


# --- a world drawn plainly from disclosure (16f-b, ARC-52; AC-16f-6) -------------------------------

## `--slice-link` for a world this client has no depiction of (`SlicePlainDepiction`): from the seat's
## place, through every doorway it discloses and back, on the real controller against a real server,
## never teleported. Nothing names a place: the walk is the world's own passages, in disclosed order.
## Pass: seated in a drawn place; each place reached is drawn as a shell from its `place-shape`; the
## server's place changes at every doorway, there and back; every move accepted; the server's view of
## the body where it was last reported; SHOWN lists every place walked through.
func _passages_check() -> void:
	print("== 16f-b -- a world drawn plainly from disclosure, walked through its doorways ==\n")
	var link := slice.link
	if link == null:
		print("FAIL: no --server= given")
		return
	var waited := 0.0
	while waited < 10.0 and (not link.client.is_seated() or link.here == "" or link._reconcile):
		await get_tree().process_frame
		waited += get_process_delta_time()
	if not link.client.is_seated():
		print("FAIL: not seated after 10 s")
		return
	await _hold(0.8)
	var lay := link.layout
	var fails := 0
	var home := link.here
	print("seated   observer %s in %s; the anchor %s" % [link.client.observer, _where(link), lay.anchor])
	if lay.drawn_as.get(home, "") != SliceLayout.SHELL or not link.shells.nodes.has(home):
		fails += 1
		print("FAIL: the seat's place is not drawn as a shell from its disclosure (%s)" % _where(link))
	var walked := [home]
	for p in lay.passages.get(home, []).duplicate():
		var to: String = p["to"]
		var there: bool = await _cross_doorway(link, p)
		print("cross    %s -> %s: body at %s, server place %s" % [home, to, player.global_position, _where(link)])
		if not there:
			fails += 1
			print("FAIL: the server did not move the player into %s" % to)
			break
		await _hold(0.5)
		if not link.shells.nodes.has(to):
			fails += 1
			print("FAIL: %s is not drawn from its disclosure once stood in" % to)
		walked.append(to)
		var back := {}
		for q in lay.passages.get(to, []):
			if q["to"] == home:
				back = q
		if back.is_empty():
			fails += 1
			print("FAIL: %s discloses no doorway back to %s" % [to, home])
			break
		var returned: bool = await _cross_doorway(link, back)
		print("cross    %s -> %s: body at %s, server place %s" % [to, home, player.global_position, _where(link)])
		if not returned:
			fails += 1
			print("FAIL: the server did not move the player back into %s" % home)
			break
	if walked.size() < 2:
		fails += 1
		print("FAIL: the seat's place discloses no doorway to walk through")
	print("places   the server's place, as observed: %s" % [link.place_changes])
	var moves := link.answers.filter(func(a): return a["action"] == SliceLink.MOVE_ACTION)
	var refusals := moves.filter(func(a): return a["result"] != "accepted")
	print("move     %d reports, %d accepted, %d not" % [moves.size(), moves.size() - refusals.size(),
		refusals.size()])
	for r in refusals:
		print("         NOT ACCEPTED: %s" % JSON.stringify(r))
	if moves.is_empty() or not refusals.is_empty():
		fails += 1
		print("FAIL: every move through the doorways must be accepted")
	var tok := link.report_position()
	var sent: Dictionary = link.last_sent_local.duplicate()
	var t := 0.0
	while t < 3.0 and not _answered(link, tok):
		await get_tree().process_frame
		t += get_process_delta_time()
	await _hold(0.6)
	var seen: Variant = link.client.latest.self_location().get("local")
	print("position sent %s, server now says %s" % [sent, seen])
	if typeof(seen) != TYPE_DICTIONARY or int(seen.get("x", -1)) != int(sent["x"]) \
			or int(seen.get("y", -1)) != int(sent["y"]):
		fails += 1
		print("FAIL: the server's view of the player is not where the player reported")
	var shown := _print_shown(link)
	var listed := []
	for entry in shown.get("places", []):
		listed.append(entry["place"])
	for place in walked:
		if not listed.has(place):
			fails += 1
			print("FAIL: SHOWN does not list %s" % place)
	print("bound    %s" % JSON.stringify(lay.drawn_as))
	print("\n%s" % ("all link checks pass" if fails == 0 else "%d LINK CHECKS FAILED" % fails))
	link.client.disconnect_from_world("probe done")
	await _hold(0.2)


## Walk through the doorway of passage `p` of the place the body is in (`p` as `SliceLayout.passages`
## keeps it), on the real controller: to a point a metre inside the doorway, then out past the floor's
## edge through the wall's gap. True when the server's next observations put the body in `p["to"]`.
func _cross_doorway(link: SliceLink, p: Dictionary) -> bool:
	var from := link.here
	var shape: Variant = link.client.latest.component_value(from, "place-shape")
	if typeof(shape) != TYPE_DICTIONARY:
		print("FAIL: %s discloses no place-shape to find its doorway's side" % from)
		return false
	var at := link.layout.to_scene(from, p["here"])
	var n := SliceShells.outward(shape, p["here"])
	var out := MineWorldSpace.to_3d({"x": n.x * 1000.0, "y": n.y * 1000.0})
	out = Vector3(out.x, 0.0, out.z).normalized()
	await _walk_to(at - out * 1.0, 15.0)
	await _walk_to(at + out * 1.2, 6.0)
	var t := 0.0
	while t < 3.0 and link.here != p["to"]:
		await get_tree().process_frame
		t += get_process_delta_time()
	await _hold(0.5)
	return link.here == p["to"]


## A route step's tags: the step itself, or the tags of a step that names a point.
static func _step_tags(step: Variant) -> PackedStringArray:
	return step["tags"] if step is Dictionary else PackedStringArray(step)


## A route step's point in the place the body stands in (`at`, millimetres in that place's frame), walked
## to by the world's route on the real controller, round the people on it, then held against the server's
## own view of the body: still in `place`, within 0.5 m (two capsule radii) of the point. Then back the same
## way to where the step began, so the next step leaves by the door as any step does. Returns the failures.
func _to_route_point(link: SliceLink, tags: PackedStringArray, at: Vector2) -> int:
	var place := link.here
	var back := link.to_world(place, player.global_position)
	var goal := {"x": int(at.x), "y": int(at.y)}
	await _route_to(link, goal, 20.0, true)
	await _hold(0.5)
	var tok := link.report_position()
	var t := 0.0
	while t < 3.0 and not _answered(link, tok):
		await get_tree().process_frame
		t += get_process_delta_time()
	await _hold(0.6)
	var seen: Variant = link.client.latest.self_location().get("local")
	var off := INF
	if typeof(seen) == TYPE_DICTIONARY and link.here == place:
		off = Vector2(float(seen.get("x", 0)) - at.x, float(seen.get("y", 0)) - at.y).length() / 1000.0
	print("point    in the entry tagged %s, to (%d, %d) mm: server place %s, local %s, %.2f m off"
		% [",".join(tags), goal["x"], goal["y"], _where(link), JSON.stringify(seen), off])
	if off > 0.5:
		print("FAIL: the body did not reach the route's point in %s (%.2f m off; 0.5 m allowed)" % [place, off])
		return 1
	await _route_to(link, back, 20.0, true)
	print("point    back in %s at %s" % [_where(link), player.global_position])
	return 0


## The bound place drawn as the depiction entry with exactly `entry_tags`, or "".
static func _place_of_entry(lay: SliceLayout, entry_tags: PackedStringArray) -> String:
	for e in lay.depiction.depictions():
		if ",".join(e["tags"]) != ",".join(entry_tags):
			continue
		if e["drawn_as"] == SliceLayout.STREET:
			return lay.street
		for p in lay.doors:
			if p != lay.street and lay.doors[p] == e["door"]:
				return p
	return ""


## Walk through the bound doors into `target` (or out to the street), on the real controller; true when
## the server's next observations put the body there. A room opens off the street or off another room
## (a ticket office off a waiting room, ARC-179): the walk leaves rooms until it stands in one the target
## opens off, directly or through others, then enters room by room.
func _cross(link: SliceLink, target: String) -> bool:
	var lay := link.layout
	var chain := [target]
	while chain[-1] != lay.street and chain.size() < 8:
		chain.append(_opens_off(lay, chain[-1]))
	while not (link.here in chain):
		if not await _through_door(link, _opens_off(lay, link.here), false):
			return false
	for k in range(chain.find(link.here) - 1, -1, -1):
		if not await _through_door(link, chain[k], true):
			return false
	return link.here == target


## The first enterable room, matching `_room(0)`, with indexing checked before traversal.
func _first_room_place(lay: SliceLayout) -> String:
	for e in lay.depiction.depictions():
		var door := int(e["door"])
		if e["drawn_as"] != SliceLayout.ROOM or door < 0:
			continue
		if door >= lay.depiction.doors().size():
			return ""
		if float(lay.depiction.doors()[door][4]) > 0.0:
			var room := _place_of_entry(lay, e["tags"])
			var parent := room
			var visited := []
			while parent != lay.street:
				var index := int(lay.doors.get(parent, -1))
				if parent in visited or visited.size() >= 7 or index < 0 \
						or index >= lay.depiction.doors().size():
					return ""
				visited.append(parent)
				parent = _opens_off(lay, parent)
			return room
	return ""


## Only the Cafe link scenario needs to leave an arbitrary initial seat around furniture.
## Keep sibling route probes' doorway behavior unchanged. Cycles/missing doors fail explicitly.
func _link_to_street(link: SliceLink) -> bool:
	var lay := link.layout
	var visited := []
	while link.here != lay.street:
		var here := link.here
		var door := int(lay.doors.get(here, -1))
		if here in visited or door < 0 or door >= lay.depiction.doors().size():
			print("FAIL: no usable outward doorway from %s" % here)
			return false
		visited.append(here)
		var inp := SliceLayout.in_point(lay.depiction.doors()[door])
		var before := link.answers.size()
		await _route_to(link, link.to_world(here, inp), 12.0, true)
		for answer in link.answers.slice(before):
			if answer["result"] != "accepted":
				print("FAIL: departure intent was refused: %s" % JSON.stringify(answer))
				return false
		if not await _through_door(link, _opens_off(lay, here), false):
			print("FAIL: could not leave %s through its doorway" % here)
			return false
	return true


## The place a room's bound door opens from: the drawn place whose volume holds the door's out-point,
## else the street.
static func _opens_off(lay: SliceLayout, room: String) -> String:
	if room == lay.street or not lay.doors.has(room):
		return lay.street
	var outp := SliceLayout.out_point(lay.depiction.doors()[lay.doors[room]])
	for v in lay.depiction.place_volumes():
		var place := lay.place_of_volume(String(v.get_meta("place_id", "")))
		if place == "" or place == room or place == lay.street:
			continue
		var cs := v.get_child(0) as CollisionShape3D
		if cs == null or not (cs.shape is BoxShape3D):
			continue
		var half := (cs.shape as BoxShape3D).size * 0.5
		var local := v.global_transform.affine_inverse() * outp
		if absf(local.x) <= half.x and absf(local.z) <= half.z:
			return place
	return lay.street


## One doorway: in through `place`'s bound door (`inward`), or out through the door of the room the body
## stands in, to `place`.
func _through_door(link: SliceLink, place: String, inward: bool) -> bool:
	var lay := link.layout
	var d: Array = lay.depiction.doors()[lay.doors[place if inward else link.here]]
	var outp := SliceLayout.out_point(d)
	var inp := SliceLayout.in_point(d)
	var outward := Vector3(outp.x - inp.x, 0.0, outp.z - inp.z).normalized()
	if inward:
		await _walk_to(outp + outward * 0.8, 15.0)
		await _walk_to(outp, 4.0)
		await _walk_to(inp - outward * 1.0, 6.0)
	else:
		await _walk_to(inp, 12.0)
		await _walk_to(outp + outward * 1.2, 6.0)
	var t := 0.0
	while t < 3.0 and link.here != place:
		await get_tree().process_frame
		t += get_process_delta_time()
	await _hold(0.5)
	return link.here == place


## The people drawn here now, each with the look the world disclosed and the character the cast binding
## resolved; every one drawn as a cast character is kept in `cast` (id -> character), and every figure's
## look, character and body kind in `_route_people` for `_people_check`.
func _people(link: SliceLink, cast: Dictionary) -> void:
	for id in link.figures:
		var n := link.figures[id] as NPC
		var look: String = n.get_meta("look", "")
		var character: String = n.get_meta("character", "")
		var body := _body_kind(link, character)
		print("person   %s (%s) in %s: look %s, character %s, body %s" % [id, link.display_label(id),
			link.here, look if look != "" else "-", character if character != "" else "(town figure)", body])
		if character != "":
			cast[id] = character
		_route_people[id] = {"look": look, "character": character, "body": body,
			"clips": SliceActivities.undisclosed(n)}


## id -> { look, character, body, clips } for every person drawn along the route.
var _route_people := {}


static func _body_kind(link: SliceLink, character: String) -> String:
	return String(link.cast.body_for(character).get("kind", "town")) if link.cast != null else "town"


## S33-g (AC-g-1, AC-g-3, AC-g-4; ARC-173), for any world: every person whose disclosed look the pack
## binds is drawn as that look's own character, never as an extra; no extra and no decor figure is one
## of this world's own people (`casts`); no figure and no decor figure can play an activity clip,
## because no disclosure names one. A body drawn as the town figure only because its files are Git LFS
## pointers (CI's checkout) is reported, not failed: the binding is what is checked here. Returns the
## failures.
func _people_check(link: SliceLink, _cast: Dictionary) -> int:
	var fails := 0
	var c := link.cast
	if c == null:
		return 0
	var key := SliceWorlds.current.key if SliceWorlds.current != null else ""
	var own: Array = c.casts.get(key, []) if typeof(c.casts.get(key, [])) == TYPE_ARRAY else []
	var own_characters := own.map(func(l: String) -> String: return String(c.looks.get(l, "")))
	var bodies := {}
	for id in _route_people:
		var s: Dictionary = _route_people[id]
		var look: String = s["look"]
		bodies[s["body"]] = int(bodies.get(s["body"], 0)) + 1
		if look != "" and c.looks.has(look) and s["character"] != String(c.looks[look]):
			fails += 1
			print("FAIL: %s has the look %s but is drawn as %s, not as their own character"
				% [id, look, s["character"]])
		if (look == "" or not c.looks.has(look)) and s["character"] in own_characters:
			fails += 1
			print("FAIL: %s is drawn as an extra who is one of this world's own people (%s)"
				% [id, s["character"]])
		if not (s["clips"] as PackedStringArray).is_empty():
			fails += 1
			print("FAIL: %s can be drawn playing %s, which no disclosure names (ARC-173)"
				% [id, ",".join(s["clips"])])
	for e in c.extras:
		if e in own_characters:
			fails += 1
			print("FAIL: the extras hold %s, one of this world's own people" % e)
	var decor := 0
	for n in get_tree().root.find_children("Decor_*", "NPC", true, false):
		var npc := n as NPC
		decor += 1
		var ch: String = npc.get_meta("character", "")
		if ch in own_characters:
			fails += 1
			print("FAIL: decor figure %s is drawn as %s, one of this world's own people" % [npc.name, ch])
		if npc.pose == NPC.Pose.SIT:
			fails += 1
			print("FAIL: decor figure %s sits (F-S33g-4)" % npc.name)
		var clips := SliceActivities.undisclosed(npc)
		if not clips.is_empty():
			fails += 1
			print("FAIL: decor figure %s can be drawn playing %s (ARC-173)" % [npc.name, ",".join(clips)])
	if decor > SliceDecor.MAX:
		fails += 1
		print("FAIL: %d decor figures, more than %d" % [decor, SliceDecor.MAX])
	print("people   %d drawn along the route, bodies %s; extras %s; decor %d %s" % [_route_people.size(),
		JSON.stringify(bodies), JSON.stringify(c.extras), decor, JSON.stringify(SliceDecor.drawn.map(
			func(d: Dictionary) -> String: return "%s %s" % [d["character"], d["pose"]]))])
	return fails
