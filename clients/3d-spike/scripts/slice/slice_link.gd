## The slice as a MineWorld presentation: the one place it talks to a world.
##
## Design: `.structured-coding/plans/vis-3d-godot-2/pr-01a-slice.md` sec.7a, and
## sec.7b for the move to S6's `move`. Transport, frames, identities and axes are
## all `clients/protocol/mineworld` (adopted by symlink, `ADOPTION.md` sec.1).
## This file adds only what is the slice's own: where each of the world's places
## sits in this scene, which perceived people to draw, and when to report the
## player's body.
##
## The one action it names is `move`, the body's strides. Every interaction
## request is built by `intents.gd` (`SliceIntents`), and what the player is
## looking at is `targeting.gd`'s ray (`SliceTargeting`): this file connects
## them to the world (step-15 §19).
##
## What it never does (`ADOPTION.md` sec.3.3): decide whether an action is
## allowed, compare positions to decide whether to submit, or keep a list of
## what actions exist. It reports intent; the server answers. In particular it
## does not decide whether the door may be crossed -- it reports the body on the
## far side, and the movement system answers.
class_name SliceLink
extends Node

## S6's one movement action (`DECISIONS.md` `ARC-26`; `server/PROTOCOL.md` sec.6.2).
const MOVE_ACTION := "move"

## THE REPORTING RULE (`PROTOCOL.md` sec.6.2): report a `move` before the body has
## travelled MAX_STRIDE (2 m) since the last position the server accepted. The
## cadence is `MineWorldKeyReports`, the same in both clients: at the
## controller's 3.10 m/s jog a report every ~0.16 s, against the rule's ~0.65 s.
## It is a request cadence, not a rule this client enforces -- the server decides
## every stride.
const REPORT_DIST := MineWorldKeyReports.LEAST_M
const REPORT_MOST := MineWorldKeyReports.STRIDE_M
const REPORT_TURN := deg_to_rad(20.0)
## The shortest gap between two reports, so a body standing still and turning, or pressing into somebody, does not
## flood the connection.
const REPORT_GAP := MineWorldKeyReports.GAP_S
## A jump moves the body in height only (`Player.JUMP_HEIGHT`). Height is never
## reported: the world's places are floors, and reporting a body 0.45 m in the
## air would be reporting a rendered moment as a world fact. So a jump straight
## up sends nothing, and a running jump sends the same strides a walk does.
const REPORT_HEIGHT := false

## THE SPATIAL BINDING -- where each of the world's places sits in this scene --
## is `SliceLayout`'s (step-15 §20, D-16c-2): it learns every place, its
## identity and its doorways from what the server discloses, and binds each to
## the drawn door its doorway lands on. This file keeps no list of the world's
## places; it asks the layout where to draw and which place the body is in.
## Since S7 the movement system DISCLOSES the doorways: the observer's own
## place carries a `passages` component listing, for each way out, the place it
## leads to and the doorway's position on both sides.


## A status line for the player, as a catalog key and its arguments, already in
## display labels: never an entity id (the ids go to the log only). The HUD words
## it in the language selected (S20). `notice` marks the ones worth a toast.
signal said(key: String, args: Dictionary, notice: bool)
## One line of conversation, as a player reads it: `Barista: words`, with the world seconds it was said
## from and until (PR CC-d: a heard line's history entry carries both; `null` when the record does not).
signal spoke(line: String, at: Variant, until: Variant)
## Every observation the link receives, before anything is drawn (S35 N-e: the needs rows show in any place).
signal observed(obs: MineWorldObservation)
## The player asked to say something to `target` (E facing them, or "talk" in their menu): the
## words are typed in the talk line (`SliceTalkLine`, PR 16g1), which sends them with `talk_to`.
signal wants_words(target: String)
## The player chose an act in a menu that needs a typed line: `affordance`, as offered (#1082).
signal wants_line(affordance: Dictionary)

## The kinds of answer a result can be, by their catalog keys (S20).
const RESULT_KINDS := {
	"rejected": "link.kind.rejected",
	"unavailable": "link.kind.unavailable",
}

## Tags that say what kind of thing an entity is in general rather than who it
## is: skipped when a role is read from the tags (`display_label`).
const GENERIC_TAGS := ["public", "staff", "outdoor", "residential"]

var client: MineWorldClient
## The world instance the latest welcome named (`PROTOCOL.md` §5): which running world this is.
var instance := ""
var player: SlicePlayer
var world_root: Node3D

var layout := SliceLayout.new()    ## where each of the world's places is drawn
var here := ""                     ## the place the world last put the body in, as the world named it
## EntityId string -> the figure drawn for every person perceived now; the
## dictionary `SliceFigures` keeps, which builds and moves them (D-16c-8)
var figures := {}
var _figures: SliceFigures
var last_sent_local := {}          ## the last position reported, as sent
var answers: Array[Dictionary] = []
## Every entry of the observer's own disclosed conversation history, in order.
var heard: Array = []
## Every place change the server's observations showed, in order: [from, to].
var place_changes: Array = []

var _last_pos := Vector3.INF
var _last_yaw := 0.0
var _since := 0.0
var _tokens := {}                  ## token -> action type, for the transcript
var _reconcile := true             ## put the body where the next observation says (the first view)
## The current place's disclosed walls and solids, as invisible colliders
## (step-11 §22 SD-E4).
var bodies := SliceClientBodies.new()
## The furniture of every place stood in, drawn from the world's data (ARC-307).
var furnishings: SliceFurnishings = null
## Who is drawn seated where: the shared sit decision, drawn with the world's sit-point depictions
## (S33-f, ARC-145).
var seating: SliceSeating = null
## Every place no depiction draws, drawn plainly from its disclosure, styled by the pack (16f-b, ARC-52).
var shells: SliceShells = null
## Every closed drawn door a shell is bound behind, made passable (3D-UP R-1, C1).
var shell_doors := SliceShellDoors.new()
## The world instance the layout was learned in; a new one drops it (`ARC-45` point 2).
var _instance := ""
## The drawn place's loose objects (SD-E7).
var objects: SliceObjects
## When the drawn body must take the server's position (SD-E8, ARC-50). No
## other code moves the body to a server position (I-S14-4).
var correction := SliceCorrection.new()
## Keeps the body on this side of a doorway until the world has let it across (#857).
var doorway := DoorwayHold.new()
## How many reports carried the wished stride (press-through), for the log and the probe.
var press_reports := 0
var _unknown_said := false
## What the player was told of the connection's end, or null while it has not ended.
var _ended: MineWorldText.Ref = null
## The lines that [member _ended] holds, as worded: one said again is shown again and not added again.
var _told := []
## EntityId string -> the label last shown for it, so someone heard after they
## have left view is still named as they were seen
var _labels := {}
## EntityId string -> the `display-name` payload last disclosed for it (`{name, forms}`), so the screen names
## it in the language selected now, even after it has left view (`shown_label`, `ARC-363`)
var _named := {}
var intents := SliceIntents.new()  ## every interaction request, and what each token asked
var things: SliceThings            ## what the things the world mentions are called (PR 16d)
## The pack's cast binding: which body draws a person, from the look the world disclosed (ARC-92).
var cast: SliceCast = null


static func address_from_args() -> String:
	for a in OS.get_cmdline_user_args():
		if a.begins_with("--server="):
			return a.substr(9)
	return ""


static func seat_from_args() -> String:
	for a in OS.get_cmdline_user_args():
		if a.begins_with("--seat="):
			return a.substr(7)
	return "visitor"


## The server's invite (`--invite=`), required on every server (`server/PROTOCOL.md` §4.1). Passed to
## the protocol module and never shown or logged.
static func invite_from_args() -> String:
	for a in OS.get_cmdline_user_args():
		if a.begins_with("--invite="):
			return a.substr(9)
	return ""


## The player's nickname (`--nickname=`), shown to this connection only.
static func nickname_from_args() -> String:
	for a in OS.get_cmdline_user_args():
		if a.begins_with("--nickname="):
			return a.substr(11)
	return "player"


func start(address: String, seat: String, invite: String, nickname: String) -> void:
	cast = SliceCast.load_pack(SlicePack.select().dir)
	# the extras this world's depiction asks for (step-26 E-2, S33-g): another world's people
	if SliceWorlds.current != null:
		cast.use_extras_from(SliceWorlds.current.extras_from(), SliceWorlds.current.key)
	furnishings = SliceFurnishings.load_pack(SlicePack.select().dir)
	shells = SliceShells.load_pack(SlicePack.select().dir)
	seating = SliceSeating.new(SlicePack.select().dir, SliceWorlds.key())
	_figures = SliceFigures.new()
	_figures.name = "Figures"
	_figures.world_root = world_root
	_figures.layout = layout
	_figures.cast = cast
	_figures.seat_heights = seating.heights()
	add_child(_figures)
	figures = _figures.nodes
	objects = SliceObjects.new()
	objects.name = "Objects"
	objects.world_root = world_root
	objects.layout = layout
	add_child(objects)
	player_seat = SlicePlayerSeat.new()
	player_seat.name = "PlayerSeat"
	player_seat.link = self
	add_child(player_seat)
	client = MineWorldClient.new()
	client.name = "MineWorldClient"
	add_child(client)
	client.submitted_request.connect(_on_submitted)
	client.welcomed.connect(_on_welcomed)
	client.clock_changed.connect(func(_at: int, scale: int, _paused: bool) -> void: _scaled(scale))
	client.observed.connect(_on_observed)
	client.resolved.connect(_on_resolved)
	client.refused.connect(_on_refused)
	client.disconnected.connect(func(reason: String) -> void:
		_ended = null
		_told.clear()
		_say_of_the_end("disconnected: %s" % reason, "link.disconnected", {"reason": _shown_reason(reason)})
		_forget_pending())
	things = SliceThings.new(self)
	client.reconnecting.connect(func(_attempt: int) -> void: _forget_pending())
	client.closing.connect(func(reason: String, _detail: String) -> void:
		_say("the server closed the connection: %s" % reason, "link.server_closed",
			{"reason": _shown_reason(reason)}, true))
	intents.unsent.connect(_on_unsent)
	client.connect_to_world(address, seat, invite, nickname)
	_say("connecting to %s as %s" % [address, seat], "link.connecting", {"address": address, "seat": seat})


## `log_line` is the English line the log prints, exactly as before S20
## (INV-SET-6); `key` and `args` are what the player reads, worded by the HUD in
## the language selected. `log_detail` adds the identities and raw values for the
## log, and is never put on screen.
func _say(log_line: String, key: String, args: Dictionary = {}, notice := false, log_detail := "") -> void:
	print("[link] " + log_line + ("  [%s]" % log_detail if log_detail != "" else ""))
	said.emit(key, args, notice)


## What the player is told when the connection is lost. Once it has ended, each further line is added to the one that
## says so (#1104): there is one place for a message, and none of them may hide another. A line it holds already is not
## added again: all of it is only shown again.
func _say_of_the_end(log_line: String, key: String, args: Dictionary, log_detail := "") -> void:
	if _ended != null:
		var line := MineWorldText.text(key, args)
		if _told.has(line):
			key = _ended.key
			args = _ended.args
		else:
			_told.append(line)
			args = {"said": _ended, "more": MineWorldText.ref(key, args)}
			key = "link.disconnected.more"
	if _ended != null or key == "link.disconnected":
		_ended = MineWorldText.ref(key, args)
	_say(log_line, key, args, true, log_detail)


func _on_welcomed(seat: String, observer: String, world: Dictionary) -> void:
	_ended = null
	# A new world instance: what was learned of the last one, and drawn from it, is dropped.
	instance = String(world.get("instance", ""))
	if _instance != "" and instance != _instance:
		place_names.reset()
		layout.forget()
		shells.forget()
		shell_doors.forget()
	_instance = instance
	_scaled(int(world.get("time_scale", 1)))
	_say("seated as %s" % seat, "link.seated", {"seat": seat}, true,
		"observer %s, world %s" % [observer, world.get("instance", "?")])


## Whether the link knows where the seat is (3D-UP C2): seated, the world has named the
## place the body is in, and an observation of it is at hand. The player's loading layer
## waits on this: in a place this client cannot draw it ends on the worded state
## (`link.in_place_undrawn`) with input and Quit working, and the body is placed by the
## first observation of a drawn place, whenever that comes (`_reconcile` stays set).
func is_known() -> bool:
	return client != null and client.is_seated() and client.latest != null and here != ""


## Whether the body is placed: known, and standing where the first observation of a drawn
## place put it. Probes wait on this before they act, through this one predicate rather
## than each re-reading the link's fields, so a scripted run in an undrawn place still
## fails by name.
func is_placed() -> bool:
	return is_known() and not _reconcile


## THE ONE PLACE an entity is named for the player: every figure label, every
## HUD line and every conversation line comes from here, and none of them ever
## shows a bare entity id.
##
## The name the world disclosed comes first (the `naming` pack, S8 PR 10c). A
## world without it, or an entity nobody named, falls back to its role: the
## first tag that says who it is rather than what kind of thing it is,
## capitalised -- `barista` -> "Barista". The observer is "You"; an entity with
## nothing to go on is "Someone".
func display_label(id: String) -> String:
	if client != null and id == client.observer:
		return "You"
	var obs := client.latest if client != null else null
	if obs != null and not obs.entity(id).is_empty():
		var shown := _disclosed_name(obs, id)
		if shown == "":
			shown = _role(obs.entity(id).get("tags", []))
		if shown != "":
			_labels[id] = shown
		var named := obs.component(id, "display-name")
		if not named.is_empty():
			_named[id] = named
		else:
			_named.erase(id)  # a name withdrawn while in view is not shown on from the cache (#668 review)
	return _labels.get(id, "Someone")


## `display_label` as the player reads it, for a message's argument: the disclosed
## name in the language selected when the world's author wrote a form for it
## (`ARC-363`; never translated, `ARC-70`), else the name or role as the world
## states it, or "You" / "Someone" as a catalog reference, worded in the language
## selected whenever the message is rendered. The log keeps `display_label`, the
## world's own name, whatever the language (INV-SET-6).
func shown_label(id: String) -> Variant:
	if client != null and id == client.observer:
		return MineWorldText.ref("link.you")
	var label := display_label(id)
	if not _labels.has(id):
		return MineWorldText.ref("link.someone")
	if _named.has(id):
		var form := MineWorldObservation.form_for(_named[id], MineWorldText.language()).strip_edges()
		if form != "":
			return form
	return label


## `shown_label` worded now, for a node's text (a figure's label).
func shown_text(id: String) -> String:
	var said: Variant = shown_label(id)
	return MineWorldText.text(said.key) if said is MineWorldText.Ref else String(said)


## The names of places the world disclosed, now or before.
var place_names := MineWorldPlaceNames.new()


## A place as the player reads it: its name, else its tags, else "" (`MineWorldPlaceNames.words`).
func place_words(id: String) -> String:
	return place_names.words(client.latest if client != null else null, id, layout.tags.get(id, []))


## A server's code as the player reads it: `reason.<code>` (S20 §3.6), as a
## catalog reference, or the readable form when the code is not one a catalog
## could hold.
static func _shown_reason(code: Variant) -> Variant:
	if typeof(code) == TYPE_DICTIONARY and not (code as Dictionary).is_empty():
		code = (code as Dictionary).keys()[0]
	if typeof(code) != TYPE_STRING or String(code) == "":
		return _readable(code)
	for c in String(code):
		if not (c in "abcdefghijklmnopqrstuvwxyz0123456789_-"):
			return _readable(code)
	return MineWorldText.code_ref("reason", String(code))


## The name the world disclosed for a perceived entity, as the world states it
## (its default name, whatever the language selected), or "" when it disclosed
## none: the `naming` pack's `display-name`, read by the protocol module's own
## `display_name` (`ARC-31`) so the payload's shape lives in one place. The log
## names entities by it (INV-SET-6); `_shown_name` is the player's.
func _disclosed_name(obs: MineWorldObservation, id: String) -> String:
	return obs.display_name(id).strip_edges()


## The disclosed name in the selected language when the world's author wrote a
## form for it, else the default (`shown_name`, `ARC-363`), or "": for the screen.
func _shown_name(obs: MineWorldObservation, id: String) -> String:
	return obs.shown_name(id, MineWorldText.language()).strip_edges()


## The name over the doorway of the observer's place that leads to `to`, in the
## selected language: the `naming` pack's `door-names` (`ARC-363`), else the
## destination's own disclosed name, else `fallback` (the depicted door's label).
func door_text(to: String, fallback: String = "") -> String:
	var obs := client.latest if client != null else null
	if obs != null:
		var doors := obs.door_names()
		if doors.has(to):
			return MineWorldObservation.form_for(doors[to], MineWorldText.language())
		var shown := _shown_name(obs, to)
		if shown != "":
			return shown
	return fallback


static func _role(tags: Variant) -> String:
	if typeof(tags) != TYPE_ARRAY:
		return ""
	for t in tags:
		var tag := String(t).strip_edges()
		if tag != "" and not GENERIC_TAGS.has(tag):
			return tag.capitalize()
	return ""


## Reconcile the scene with the newest view. An observation is exhaustive, so a
## person no longer listed is no longer perceived and their figure goes.
## The time scale everyone is drawn at (`ARC-391`): the world walks 1.34 m per world second, so at scale s a walk
## is drawn s times faster, the player's keys included. Drawing only.
var time_scale := 1


func _scaled(scale: int) -> void:
	time_scale = maxi(1, scale)
	if _figures != null:
		_figures.time_scale = time_scale
	if player != null:
		player.time_scale = time_scale


func _on_observed(obs: MineWorldObservation) -> void:
	place_names.learn(obs)
	observed.emit(obs)
	if player != null:
		var gait: Dictionary = obs.own_component("gait")
		if gait.has("speed_mm_s"):
			player.world_speed = float(gait["speed_mm_s"]) / 1000.0
		player.time_scale = time_scale
	var place := obs.place()
	if place == "":
		return
	var misses_before := layout.misses.size()
	var askew_before := layout.askew.size()
	layout.learn(obs)
	shells.observe(obs, layout, world_root)
	shell_doors.observe(layout, shells, world_root)
	things.learn(obs)
	# The station's fixtures show what the world disclosed in their places (S29-e §5.6, ARC-108).
	StationFixtures.learn(obs)
	StationFixtures.refresh(layout)
	if layout.misses.size() != misses_before:
		for p in layout.misses:
			var m: Dictionary = layout.misses[p]
			print("[link] the doorway to place %s binds nothing: %s; nearest drawn door %s at %.2f m"
				% [p, m["why"], m["nearest"], m["distance"]])
	if layout.askew.size() != askew_before:
		for ways in layout.askew:
			var a: Dictionary = layout.askew[ways]
			print("[link] the doorway from place %s to place %s is %.2f m out of line: %s" % [a["from"], a["to"], a["distance"], a["why"]])
	if place != here:
		# through a doorway whose two sides do not lie opposite each other, nobody can be drawn walking
		for g in layout.gaps(here):
			_reconcile = _reconcile or (g.to == place and not layout.in_line(here, g))
		if here != "":
			place_changes.append([here, place])
			# the old place's people are no longer perceived, and not by a door
			_figures.clear()
			player_seat.clear()
		# A place the scene has not bound -- a seat that starts outside the
		# café, or a doorway that lands on no drawn door -- is said, not drawn.
		var drawn := layout.is_drawn(place)
		var where := "in the %s%s" % [display_label(place), "" if drawn else " (not drawn by this slice)"]
		_say(where, "link.in_place" if drawn else "link.in_place_undrawn",
			{"place": shown_label(place)}, false, "place %s" % place)
		doorway.moved_to(place, player, here)
		here = place
	_hear(obs)
	_wear(obs)
	# Nothing can be drawn in a place the layout has not bound to the scene.
	_observe_bodies(obs)
	if not layout.is_drawn(place):
		objects.observe(obs)
		return
	if furnishings.observe(obs, layout, world_root):
		print("FURNISHED ", JSON.stringify(furnishings.furnished()))
	objects.observe(obs)
	_stopped(obs)
	_prev_auth = _mm(obs.self_location().get("local"))

	# The server is the authority on where the body is. On the first view the
	# body goes where the world says it is; after that, the correction rule
	# decides when the drawn body takes the server's position (ARC-50).
	var me: Variant = obs.self_location().get("local")
	if _reconcile:
		_reconcile = false
		if typeof(me) == TYPE_DICTIONARY and player != null:
			_put_body(place, me, obs.acted_through())
			_say("placed where the world says you are", "link.placed", {}, false,
				"%s %s" % [place, JSON.stringify(me)])
	elif typeof(me) == TYPE_DICTIONARY and player != null and not player_seat.holds():
		# seated (or rising) the drawn pelvis and the server's `at` differ on purpose: no correction (SD-34f-5)
		var drawn := _mm(_body_at(place))
		var to := correction.observe(place, _mm(me), drawn, obs.acted_through())
		if to != Vector2.INF:
			var c: Dictionary = correction.history[correction.history.size() - 1]
			var snapped := player.correct_to(to_scene(place, me))
			c["snap"] = snapped
			# what stopped the body, if the world said so within the last second (for C-1's
			# classes, step-11 §22.4 as amended 2026-10-17)
			c["stop"] = {}
			for k in range(stops.size() - 1, -1, -1):
				if String(stops[k]["place"]) == place and float(c["at"]) - float(stops[k]["at"]) <= 1.0:
					c["stop"] = stops[k]
					break
			print("[link] corrected %.3f m (%s, %s form) to %s in %s; the request it reflects (%s) reported %s, the body was drawn at %s"
				% [c["size"], "snap" if snapped else "glide", c["form"], JSON.stringify(me), place,
				_tokens_kind(String(c["acted"])), c["reference"], c["from"]])

	var seen := {}
	for id in obs.ids():
		if id == obs.observer():
			continue
		var loc := obs.location_of(id)
		if loc.is_empty() or typeof(loc.get("place")) != TYPE_DICTIONARY:
			continue
		if String(loc["place"].get("entity", "")) != place:
			continue
		# a name disclosed later replaces the role on the label
		seen[id] = {"at": on_drawn_ground(to_scene(place, loc.get("local"))),
			"yaw": MineWorldSpace.yaw_to_3d_radians(loc.get("facing")) + PI, "label": shown_text(id)}
		seen[id]["look"] = obs.look(id)
		seen[id]["name"] = obs.display_name(id)
		# Walking: drawn at the world's speed for them × the time scale (`ARC-391`, `PROTOCOL.md` sec.6.2).
		var walking: Variant = obs.component_value(id, "walking")
		if typeof(walking) == TYPE_DICTIONARY and walking.has("speed_mm_s"):
			seen[id]["drawn_speed"] = float(walking["speed_mm_s"]) / 1000.0 * float(time_scale)
	var gone := {}
	for id in figures:
		if not seen.has(id):
			gone[id] = (figures[id] as Node3D).global_position
	var change := _figures.observe(seen)
	seating.observe(obs, _figures, layout, on_drawn_ground)
	if player != null:
		if not player.move_wished.is_connected(player_seat.move_wished):
			player.move_wished.connect(player_seat.move_wished)
		player_seat.observe(obs)
	for id in seen:
		if figures.has(id):
			_show_sleep(figures[id] as Node3D, id, obs)
	for id in change["arrived"]:
		_say("%s is here" % display_label(id), "link.arrived", {"who": shown_label(id)}, false,
			"perceive %s" % id)
	for id in change["left"]:
		_say("%s is no longer in view" % display_label(id), "link.left_view",
			{"who": shown_label(id)}, false, "lose %s at %s" % [id, gone[id]])
	_log_drawn(obs, place)


## `--observe-log=<file>` (S33-i, ARC-175): one JSON line per observation drawn -- the world's clock, the
## place the body is in, and each figure drawn now with its entity id, the place it is bound to and where
## it is drawn, in that place's frame (mm). A log only: nothing reads it back, and nothing drawn or sent
## changes with it.
var _observe_log: FileAccess = null
var _observe_log_opened := false


static func observe_log_from_args() -> String:
	for a in OS.get_cmdline_user_args():
		if a.begins_with("--observe-log="):
			return a.substr(14)
	return ""


func _log_drawn(obs: MineWorldObservation, place: String) -> void:
	if not _observe_log_opened:
		_observe_log_opened = true
		var path := observe_log_from_args()
		if path != "":
			_observe_log = FileAccess.open(path, FileAccess.WRITE)
			if _observe_log == null:
				push_error("the observe log %s cannot be written: %s" % [path, FileAccess.get_open_error()])
	if _observe_log == null:
		return
	var drawn := []
	for id in figures:
		var at := to_world(place, (figures[id] as Node3D).global_position)
		drawn.append({"id": id, "place": place, "x": int(round(float(at.get("x", 0)))),
			"y": int(round(float(at.get("y", 0))))})
	_observe_log.store_line(JSON.stringify({"at": obs.at(), "place": place, "figures": drawn}))
	_observe_log.flush()


## A figure carries a Zz while the world discloses it asleep (S35 N-e, AC-S35-10). The sleeping state is decided here,
## from the disclosed `asleep` record alone, and nothing after this may override it (I-Ne-6). There is no lying clip
## in the shipped character (ASSETS.md, S35 N-e C0), so a sleeper keeps its idle pose.
func _show_sleep(fig: Node3D, id: String, obs: MineWorldObservation) -> void:
	var zz := fig.get_node_or_null("Zz") as Label3D
	if zz == null:
		# where the name is, one line above it on screen: a screen-sized text keeps a world-sized
		# gap only near the camera
		zz = SliceFigures.overhead_label(MineWorldText.text("ui.glyph.asleep"), 2.05, 56)
		zz.offset = Vector2(0, 56 * 1.2)
		zz.name = "Zz"
		fig.add_child(zz)
	zz.visible = not MineWorldNeeds.asleep_of(obs, id).is_empty()


## What the observer has been told. Protocol revision 1 sends no event bodies;
## what someone said to you arrives as your own disclosed `conversation-history`
## (`ADOPTION.md` sec.6). Each new entry is shown once, as a line of
## conversation: the speaker by `display_label`, the words as plain text,
## exactly as the world states them. The speaker's identity goes to the log.
func _hear(obs: MineWorldObservation) -> void:
	var h: Variant = obs.own_component("conversation-history").get("heard", [])
	if typeof(h) != TYPE_ARRAY:
		return
	for i in range(heard.size(), (h as Array).size()):
		var e: Variant = h[i]
		if typeof(e) != TYPE_DICTIONARY:
			continue
		heard.append(e)
		var who := ""
		if typeof(e.get("speaker")) == TYPE_DICTIONARY:
			who = String(e["speaker"].get("entity", ""))
		_speak(who, e.get("utterance"), "heard from %s" % who, e.get("at"), e.get("until"))


## Put one line of conversation on screen and in the log. The words are shown
## as text, never as an encoded value: an utterance is a string, and quoting or
## escaping it is a transport's business, not the player's. The speaker is named
## in English in the log and in the language selected on screen (S20); the words
## are the world's and are never translated.
func _speak(who: String, utterance: Variant, log_detail: String, at: Variant = null,
		until: Variant = null) -> void:
	var words := (String(utterance) if typeof(utterance) == TYPE_STRING
		else str(utterance)).strip_edges()
	var logged := display_label(who) if who != "" else "Someone"
	var shown := shown_text(who) if who != "" else MineWorldText.text("link.someone")
	print("[link] %s  [%s]" % ["%s: %s" % [logged, words], log_detail])
	spoke.emit("%s: %s" % [shown, words], at, until)


## The player's own body follows the Person the world seated it as: the observer's
## disclosed look through the cast binding, exactly as every other figure
## (`SliceCast`, `INV-1`). Never a fixed default avatar.
func _wear(obs: MineWorldObservation) -> void:
	if cast == null or player == null or not player.has_method("wear"):
		return
	var me := obs.observer()
	var look := obs.look(me)
	var character := cast.character_for(look, me)
	var spec := cast.body_for(character)
	var key := SliceCast.body_key(character, spec)
	if player.slot == null or player.slot.body_key != key or not has_meta("worn"):
		set_meta("worn", true)
		player.wear(spec, key)
		_figures.premeasure_look(me, player.body, spec, Player.BODY_HEIGHT, player.global_position)
		print("[link] wearing %s  [observer %s, name %s, look %s]" % [
			character if character != "" else "(town figure)", me, obs.display_name(me), look])


## How far above and below its place's floor a person is looked for on the drawn ground, metres.
## (A presentation tolerance, not a rule: the server's floor is planar and decides nothing here.)
const GROUND_SEARCH_M := 1.0
## How far above and below the drawn ground's height the player's body looks for what it stands on (`_stands_at`): twice a
## kerb.
const PUT_SEARCH_M := 0.3


## A person stands on what is drawn (`DECISIONS.md` ARC-178): the depiction's ground colliders (the group
## `SliceProbeGeometry.GROUND_GROUP`: its terrain and its decks) under `at`, within GROUND_SEARCH_M. Where
## the depiction draws no such ground (Social Café's floors), `at` is unchanged.
func on_drawn_ground(at: Vector3) -> Vector3:
	if world_root == null or not world_root.is_inside_tree():
		return at
	var space := world_root.get_world_3d().direct_space_state
	var q := PhysicsRayQueryParameters3D.create(at + Vector3.UP * GROUND_SEARCH_M,
		at - Vector3.UP * GROUND_SEARCH_M, Build.LAYER_WORLD)
	var skip: Array[RID] = []
	for i in 8:
		q.exclude = skip
		var hit := space.intersect_ray(q)
		if hit.is_empty():
			return at
		var c := hit["collider"] as Node
		if c != null and c.is_in_group(SliceProbeGeometry.GROUND_GROUP) and (hit["normal"] as Vector3).y > 0.7:
			return Vector3(at.x, (hit["position"] as Vector3).y, at.z)
		skip.append(hit["rid"])
	return at
## The current place's disclosed walls and solids (`SliceClientBodies`), and with them what stops the
## body: where the place discloses its walls only they do, and the scene's art only decorates; where it
## discloses none, art still blocks (16f-b, `ARC-52`).
func _observe_bodies(obs: MineWorldObservation) -> void:
	if bodies.observe(obs, layout, world_root) and player != null:
		player.set_art_blocks(bodies.node == null)


## World millimetres in a bound place's frame -> a point in this scene.
func to_scene(place: String, local: Variant) -> Vector3:
	return layout.to_scene(place, local)


## A point in this scene -> world millimetres in a bound place's frame. Height is
## never reported (REPORT_HEIGHT).
func to_world(place: String, p: Vector3) -> Dictionary:
	return layout.to_world(place, p)


## Where the body is reported in `place`, mm: where it is drawn, except in the strip between two floors.
func _body_at(place: String) -> Dictionary:
	return DoorwayHold.reported(layout, here, place, player.global_position)


func _physics_process(delta: float) -> void:
	if client == null or not client.is_seated() or here == "" or player == null \
			or _reconcile or not layout.is_drawn(here):
		return
	# seated, rising, or on the world's walk to a seat: a `move` would stand the body up or end the walk (SD-34f-5)
	if player_seat.holds() or player_seat.walking():
		return
	_since += delta
	# A correction is being drawn, or its suspension holds: nothing is reported
	# until every request sent before it is answered (ARC-50).
	var may_report := correction.may_report() and not player.gliding()
	# Which of the world's places the body is in, by this slice's volumes and the
	# places the layout bound them to. In the door's reveal it is in no volume,
	# and there is nothing to report.
	var volume := SliceShells.keep(world_root, SliceWorld.place_at(world_root, player.global_position),
		layout.volumes.get(here, ""), player.global_position)
	var at := doorway.in_strip(layout, here, player.global_position)
	if at == "":
		at = layout.place_of_volume(volume)
	if doorway.stays():
		doorway.hold(player)
	if (volume == "" or at != "") and doorway.waits(player, here, at):
		# Across the threshold: report the body on the far side, now, and keep it on this side until the
		# answer. Whether the door may be crossed is the movement system's answer, not this client's.
		if may_report and _since >= REPORT_GAP and doorway.asks(at):
			doorway.asked(report_position(at), at, player)
		doorway.hold(player)
		return
	if not may_report:
		return
	if at == "":
		if volume != "" and not _unknown_said:
			# a room no disclosed doorway has bound (a world without one)
			_unknown_said = true
			_say("the world has disclosed no passage from here to %s; nothing to report" % volume,
				"link.no_passage", {"place": volume})
		return
	if at != here:
		# Accepted across, and not yet seen there: reported where the world let it.
		if _since >= REPORT_GAP:
			report_position(at)
		return
	var p := player.global_position
	var flat := Vector2(p.x - _last_pos.x, p.z - _last_pos.z).length() if _last_pos != Vector3.INF \
		else INF
	var turned := absf(angle_difference(player.rotation.y, _last_yaw))
	# Pressing into a person or an object, the body stands still; the travel the
	# input wished for counts instead (press-through, step-11 §22 SD-E5).
	flat = maxf(flat, player.pressed_travel)
	if _since >= REPORT_GAP and _rests_unreported(at):
		report_position(at)
		return
	var speed := maxf(Vector2(player.velocity.x, player.velocity.z).length(), player.pressed_travel / _since)
	if _since < REPORT_GAP or (flat < MineWorldKeyReports.travel_m(speed, delta) and turned < REPORT_TURN):
		return
	report_position(at)


## THE REST REPORT. The travel cadence alone leaves the last stretch of a walk unreported: a body that
## stops less than REPORT_DIST after its last report stands up to half a metre from where the server
## holds it, and every verdict that depends on distance -- a shove's 1 m reach, a kick's 800 mm -- is
## then judged at the stale point (the 3D market probe's shove came back `too_far_away` 0.74 m from
## the person, nightly triage 10-26). So a body that has come to rest, and is not pressing into
## anything, reports once where it stands, at the protocol's millimetre, unless that is what it last
## reported or what the server already holds.
func _rests_unreported(place: String) -> bool:
	if not Vector2(player.velocity.x, player.velocity.z).is_zero_approx() or player.press_dir != Vector3.ZERO:
		return false
	var at := _mm(_body_at(place))
	return at != _mm(last_sent_local) and at != _prev_auth


## Report where the body is now, in the place the slice draws it in -- or, while
## the input presses into a person or an object, the point it wished to reach
## (`Player.intended_point`, SD-E5). Prediction is local; the server is the
## authority and its next observation is the answer (`ADOPTION.md` sec.4).
func report_position(place := "") -> String:
	if place == "":
		place = here
	var p := player.global_position
	_last_pos = p
	_last_yaw = player.rotation.y
	_since = 0.0
	if player.press_dir != Vector3.ZERO:
		p = player.intended_point(_press_room(place))
		press_reports += 1
		print("[link] pressing into someone or something: reporting the wished stride, %.2f m past the body"
			% Vector2(p.x - player.global_position.x, p.z - player.global_position.z).length())
	player.reported()
	var local := DoorwayHold.reported(layout, here, place, p)
	last_sent_local = local
	var tok := client.submit(MOVE_ACTION, null, { "to": _location(place, local) },
		_location(place, local))
	_tokens[tok] = MOVE_ACTION
	return tok


## How far past the body a press may be reported, metres: the wished stride goes on growing while nothing is reported,
## and all of it from where the world last had the body has to stay a stride (#1050).
func _press_room(place: String) -> float:
	if correction.baseline == Vector2.INF or correction.baseline_place != place:
		return REPORT_DIST
	var ahead := _mm(_body_at(place)).distance_to(correction.baseline) / 1000.0
	return maxf(0.0, REPORT_MOST - ahead)


## Where the world has the body, in the scene: the newest observation's own position.
func _held_at() -> Vector3:
	return to_scene(here, {"x": _prev_auth.x, "y": _prev_auth.y})


## Every request this connection sends, as the protocol module sent it: the
## position it reported goes to the correction rule, so an observation's
## `acted_through` can be compared with it (ARC-50's exact form).
func _on_submitted(token: String, request: Dictionary) -> void:
	var at: Variant = request.get("actor_location")
	var point := Vector2.INF
	var place := ""
	if typeof(at) == TYPE_DICTIONARY and typeof(at.get("local")) == TYPE_DICTIONARY:
		point = _mm(at["local"])
		if typeof(at.get("place")) == TYPE_DICTIONARY:
			place = String(at["place"].get("entity", ""))
	correction.sent(token, point, place, String(request.get("action_type", "")) == MOVE_ACTION)


## The facts that stopped this body short (presence's `stopped-short`), for the log: what the
## stride asked for, where it ended and what was in the way -- a person's id, or nothing for a wall
## or a solid. The log's answer to "why was I corrected".
func _stopped(obs: MineWorldObservation) -> void:
	for e in obs.events_of("stopped-short"):
		var p: Variant = e.get("payload", {}).get("payload") if typeof(e.get("payload")) == TYPE_DICTIONARY else null
		if typeof(p) != TYPE_DICTIONARY or SliceObjects.id_of(p.get("person")) != obs.observer():
			continue
		var by: Variant = p.get("by")
		stops.append({"at": Time.get_ticks_msec() / 1000.0, "place": obs.place(),
			"wanted": _mm((p.get("wanted", {}) as Dictionary).get("local")),
			"reached": _mm((p.get("reached", {}) as Dictionary).get("local")),
			"by": "" if by == null else SliceObjects.id_of(by), "start": _prev_auth})
		print("[link] stopped short: wanted %s, reached %s, by %s" % [
			JSON.stringify((p.get("wanted", {}) as Dictionary).get("local")),
			JSON.stringify((p.get("reached", {}) as Dictionary).get("local")),
			"a wall or a solid" if by == null else display_label(SliceObjects.id_of(by))])


## Every stopped-short fact of this body, in order: { at (wall s), place, wanted, reached (mm),
## by ("" for a wall or a solid, else the person's id), start (the server's position for the body
## in the observation before) }.
var stops: Array = []
var _prev_auth := Vector2.INF


## What kind of request an ActionId was, for the log ("move", "talk", …, or "?").
func _tokens_kind(action_id: String) -> String:
	for a in answers:
		if String(a.get("action_id", "")) == action_id and action_id != "":
			return "%s %s" % [a["action"], action_id]
	return "? %s" % action_id


## A world position `{x, y}` as millimetres on the floor.
static func _mm(local: Variant) -> Vector2:
	if typeof(local) != TYPE_DICTIONARY:
		return Vector2.INF
	return Vector2(float(local.get("x", 0)), float(local.get("y", 0)))


func _location(place: String, local: Dictionary) -> Dictionary:
	return MineWorldSpace.location(place, local, MineWorldSpace.yaw_from_3d_radians(player.rotation.y))


## The player's own seat: E on a sit point, standing, the body drawn seated (PR S34-f C5, `SlicePlayerSeat`).
var player_seat: SlicePlayerSeat


## E acts on what the reticle meets (Q-S34f-3): seated, it stands; a sit point, it sits there (S34-e's shared
## chain); a person, or anything else, it asks for words as before.
func press_e() -> void:
	if not player_seat.press_e(aim()):
		ask_words_facing()


## The point of what the body stands on at `at`: a carriageway below its place's floor, a doorstep above it. `at` where
## nothing is drawn within PUT_SEARCH_M. It asks the physics, which knows a collider only some frames after it was made: in
## the frame in which the town is drawn this answers `at`, or what stood there before.
func _stands_at(at: Vector3) -> Vector3:
	if world_root == null or not world_root.is_inside_tree():
		return at
	var q := PhysicsRayQueryParameters3D.create(at + Vector3.UP * PUT_SEARCH_M, at + Vector3.DOWN * PUT_SEARCH_M,
		Build.LAYER_WORLD | Build.LAYER_WALK_AID)
	var hit := world_root.get_world_3d().direct_space_state.intersect_ray(q)
	return at if hit.is_empty() or (hit["normal"] as Vector3).y <= 0.7 else Vector3(at.x, (hit["position"] as Vector3).y, at.z)


## Put the body where the world holds it, and take that as correction's baseline: on the first view, and after standing
## up, when the drawn body and the server's `at` differ on purpose (SD-34f-5). `acted` is what the observation that says so
## reflects.
func _put_body(place: String, local: Variant, acted: Variant = null) -> void:
	player.global_position = _stands_at(on_drawn_ground(to_scene(place, local))) + Vector3(0, 0.02, 0)
	player.velocity = Vector3.ZERO
	player.end_glide()
	doorway.forget()
	_last_pos = player.global_position
	# The facing it stands in is the baseline too: a body placed and never turned has nothing to report. Left at 0,
	# any placed yaw over REPORT_TURN sent one spurious `move` whenever a physics frame ran before the first
	# deliberate report.
	_last_yaw = player.rotation.y
	correction.adopted(_mm(local), place, acted)


## Draw the body where the newest observation holds it, now: the next one may be a tenth of a second off, and by then a
## player with a key held has walked on and would be put back (#1070). Only where the newest shows no place this scene
## draws does the body wait for one that does.
func adopt_server_position() -> void:
	var held: Variant = client.latest.self_location().get("local")
	if client.latest.place() == here and layout.is_drawn(here) and typeof(held) == TYPE_DICTIONARY:
		_put_body(here, held, client.latest.acted_through())
	else:
		_reconcile = true


## The drawn body stays where it is, although the world holds it elsewhere on purpose: correction starts again from the
## world's position, and the next `move` reports the drawn one.
func keep_drawn_position() -> void:
	correction.adopted(_mm(client.latest.self_location().get("local")), here, client.latest.acted_through())


## E: ask for words for whoever the camera is looking at (PR 16g1 D-3DS-1). The
## person is pinned now, so turning while typing never sends the line to someone
## else (D-3DS-3). Whether they are still near enough when it is sent is the
## server's. Returns the person asked for, or "" when nobody is in view.
func ask_words_facing() -> String:
	var target := facing_person()
	if target == "":
		_say("nobody in view to talk to", "link.nobody", {}, true)
		return ""
	wants_words.emit(target)
	return target


## Say `utterance` to `target`, exactly as typed. The request is sent regardless
## of what the affordance says (ADOPTION.md sec.3.3), and nothing typed is
## checked here: an empty or over-long line is the server's to refuse (D-3DS-4).
func talk_to(target: String, utterance: String) -> String:
	var obs := client.latest
	if not SliceIntents.talk_offered(obs, target):
		var reason: Variant = SliceIntents.talk_reason(obs, target)
		var logged := "the world says talking to %s is unavailable: %s" % [display_label(target),
			_readable(reason)]
		_say(logged, "link.talk_unavailable", {"who": shown_label(target), "reason": _shown_reason(reason)},
			false, "target %s" % target)
	return intents.talk(client, target, utterance,
		_location(here, _body_at(here)))


## A typed line is held while the world offers talking to `target` `busy` (PR CC-d; `SliceTalkLine`): the
## status line and a toast say so, in `words` (`MineWorldHeldLine.waiting_words`), each person by their label.
func say_held(target: String, words: Dictionary) -> void:
	var args: Dictionary = (words["args"] as Dictionary).duplicate()
	args["target"] = shown_label(target)
	if args.has("who"):
		args["who"] = shown_label(String(args["who"]))
	if _ended != null or not client.is_seated():
		_say_of_the_end("a line for %s was not sent" % display_label(target), words["key"], args, "target %s" % target)
		return
	_say("holding a line for %s: the world says talking is busy" % display_label(target), words["key"], args,
		true, "target %s" % target)


## A server's reason code, as words: `too_far_away` -> "too far away".
static func _readable(code: Variant) -> String:
	if typeof(code) == TYPE_DICTIONARY and not (code as Dictionary).is_empty():
		code = (code as Dictionary).keys()[0]
	return String(code).replace("_", " ") if typeof(code) == TYPE_STRING else str(code)


## The perceived person the camera's ray meets first, or "" -- a wall, a
## counter or nothing in the way of the eye (`SliceTargeting`).
func facing_person() -> String:
	var id := String(SliceTargeting.aim(player.get_viewport())["entity"])
	return id if figures.has(id) else ""


func _on_resolved(token: String, action_id: String, result: Variant) -> void:
	var kind := "?"
	if typeof(result) == TYPE_STRING:
		kind = String(result)
	elif typeof(result) == TYPE_DICTIONARY and not (result as Dictionary).is_empty():
		kind = String((result as Dictionary).keys()[0])
	var req := intents.take(token)
	var what: String = req.get("action", _tokens.get(token, "?"))
	answers.append({ "token": token, "action": what, "action_id": action_id, "result": kind,
		"detail": result, "sent": last_sent_local.duplicate() })
	player_seat.answered(token, kind == "accepted")
	# A move answered other than accepted is not argued or retried: the next
	# observation shows where the world holds the body, and the correction rule
	# draws it there (`PROTOCOL.md` sec.6.2, ARC-50).
	correction.answered(token, action_id)
	doorway.answered(token, kind == "accepted", player, _held_at())
	if kind == "accepted" and what == MOVE_ACTION:
		return  # the steady stream of position reports; not worth a toast
	var log_detail := "%s %s -> %s %s" % [what, token, kind, JSON.stringify(result)]
	if req.has("words"):
		if kind == "accepted":
			# what the player said, echoed as a line of the conversation
			_say("talking to %s" % display_label(req["target"]), "link.talking_to",
				{"who": shown_label(req["target"])})
			_speak(client.observer, req["words"], log_detail)
			return
		var reason: Variant = (result as Dictionary).get(kind) \
			if typeof(result) == TYPE_DICTIONARY else result
		var logged := "can't %s %s: %s" % [SliceIntents.log_verb(what), display_label(req["target"]),
			_readable(reason)]
		_say(logged, "link.cant", {"verb": SliceIntents.verb(what), "who": shown_label(req["target"]),
			"reason": _shown_reason(reason)}, true, log_detail)
		return
	if req.has("about"):
		_offer_answered(req, kind, result, log_detail)
		return
	var detail: Variant = (result as Dictionary).get(kind) if typeof(result) == TYPE_DICTIONARY else result
	var accepted := kind == "accepted"
	var outcome := kind if accepted else "%s, %s" % [kind, _readable(detail)]
	_say("%s: %s" % [what, outcome], "link.result_accepted" if accepted else "link.result_other",
		{"action": what, "kind": MineWorldText.ref(RESULT_KINDS[kind]) if RESULT_KINDS.has(kind) else kind,
			"reason": _shown_reason(detail)}, not accepted, log_detail)


func _on_refused(code: String, token: String, _detail: String) -> void:
	var req := intents.take(token)
	answers.append({ "token": token, "action": req.get("action", _tokens.get(token, "?")),
		"result": "refused", "code": code })
	player_seat.answered(token, false)
	correction.answered(token, "")
	doorway.answered(token, false, player, _held_at())
	if req.has("about"):
		_say("refused (%s): %s" % [req["action"], code], "ui.result.refused",
			{"action": _asked(req, false), "code": code}, true, "token %s" % token)
		return
	var about := ""
	if req.has("target"):
		about = " (%s %s)" % [SliceIntents.log_verb(req["action"]), display_label(req["target"])]
	var shown := {"reason": _shown_reason(code)}
	if req.has("target"):
		shown["verb"] = SliceIntents.verb(req["action"])
		shown["who"] = shown_label(req["target"])
	_say("refused%s: %s" % [about, _readable(code)],
		"link.refused_about" if req.has("target") else "link.refused", shown, true, "token %s" % token)


## PR 16d (D-16d-7): the answer to an offer a menu sent, in words, with names -- 13b's D-b-6: done
## ("You bought Coffee"), or the world said no and why, or nothing here can do that. The log line keeps
## the action type and the identities (INV-SET-6); the screen never shows either.
func _offer_answered(req: Dictionary, kind: String, result: Variant, log_detail: String) -> void:
	var detail: Variant = (result as Dictionary).get(kind) if typeof(result) == TYPE_DICTIONARY else result
	var logged := "%s about %s: %s" % [req["action"], req["about"], kind]
	match kind:
		"accepted":
			_say(logged, "ui.result.accepted", {"done": _asked(req, true)}, true, log_detail)
		"rejected":
			_say(logged, "ui.result.rejected", {"action": _asked(req, false),
				"reason": _reason_of(String(req.get("action", "")), detail)}, true, log_detail)
		_:
			_say(logged, "ui.result.unavailable", {"action": _asked(req, false)}, true, log_detail)


## Why the world said no to an `action`, in words: the catalog's wording of that reason for that action where it
## has one (`reason.sit.target_unavailable`: "that seat is taken", PR S34-f SD-34f-5), else the reason's own. Words
## only: the code is the server's.
static func _reason_of(action: String, detail: Variant) -> Variant:
	var key := "reason.%s.%s" % [action, SliceThings.code_of(detail)]
	return MineWorldText.ref(key) if MineWorldText.has(key) else SliceThings.reason_words(detail)


## What an offer that was sent asked for, in words: its entry's wording, or its "done" wording.
func _asked(req: Dictionary, done: bool) -> Variant:
	return things.action_ref(String(req.get("action", "")), String(req.get("target", "")),
		String(req.get("about", "")), done)


## The connection dropped: everything asked for and not yet answered is said to be unknown, never resent
## (D-16d-7). So is a line of talk (#1133); its words are dropped with it.
func _forget_pending() -> void:
	doorway.forget()
	_tell_unanswered()
	# A request that finds the connection dead ends it from inside its own sending, and is noted only after that.
	_tell_unanswered.call_deferred()
	player_seat.connection_lost()


## Asked for without a connection: the player is told that it was not sent (#1142), each time. No request repeats itself:
## a held key asks once.
func _on_unsent(noted: Dictionary) -> void:
	var req := _with_subject(noted)
	_say_of_the_end("%s about %s: not sent, there is no connection" % [req["action"], req["about"]],
		"ui.result.not-sent", {"action": _asked(req, false)})


## What a key asked for is noted with its one subject, a person or a thing.
static func _with_subject(noted: Dictionary) -> Dictionary:
	return noted.merged({"about": noted["target"]})


func _tell_unanswered() -> void:
	for noted: Dictionary in intents.drop_pending():
		var req := _with_subject(noted)
		_say_of_the_end("%s about %s: unknown, the connection dropped" % [req["action"], req["about"]],
			"ui.result.unknown", {"action": _asked(req, false)})


## The position the body reports with an interaction: where it stands now, in the place it is drawn
## in (`PROTOCOL.md` §6.1).
func actor_location() -> Dictionary:
	return _location(here, _body_at(here))


## Tab with nobody under the reticle: said, not sent.
func nobody_to_offer() -> void:
	_say("nobody in view to offer anything to", "ui.menu.nobody", {}, true)


## What this client shows of the world, for the parity test (S12 13a's `SHOWN`
## report; step-15 D-16c-7): the layout's bound places and doorways, and every
## drawn figure with the observer, each at the position it is DRAWN at -- so the
## report is an instrument of the scene, not a copy of the observation. Since PR 16e it also lists
## every loose object drawn (`objects`, `{id, kind}` as `clients/protocol/ADOPTION.md` §7 says).
func shown() -> Dictionary:
	var people := []
	if client != null and player != null:
		people.append({"id": client.observer, "label": display_label(client.observer),
			"at": player.drawn_at()})
	for id in figures:
		people.append({"id": id, "label": display_label(id),
			"at": (figures[id] as Node3D).global_position})
	var report := layout.shown(here, people)
	var drawn := []
	if objects != null:
		for id in objects.nodes:
			var kind := objects.shape_of(id)
			if kind != "":
				drawn.append({"id": id, "kind": kind})
	report["objects"] = drawn
	return report


## The person the player is looking at, by the name the HUD shows, or "".
func looking_at() -> String:
	var id := facing_person()
	return shown_text(id) if id != "" else ""


## What the camera's ray meets first: `{ entity, kind, point }`, `kind` being
## "person" (a drawn figure), "object" (a drawn loose object) or "" (the scene,
## or nothing), `point` the hit point or null (`SliceTargeting`).
func aim() -> Dictionary:
	var hit := SliceTargeting.aim(player.get_viewport())
	var id := String(hit["entity"])
	var kind := ""
	if figures.has(id):
		kind = "person"
	elif objects != null and objects.nodes.has(id):
		kind = "object"
	else:
		id = ""
	if kind == "" and String(hit["sit_point"]) != "":
		kind = "sit_point"
	return { "entity": id, "kind": kind, "point": hit["point"], "sit_point": hit["sit_point"] }


## The object a throw is being aimed with (the first G picked it), or "".
var aiming := ""


## Kick the object the camera is looking at (F). Sent whatever the offers say;
## the server answers (step-11 §22 SD-E6).
func kick_facing() -> String:
	var a := aim()
	if a["kind"] != "object":
		_say("nothing in view to kick", "link.nothing_to", {"verb": SliceIntents.verb(SliceIntents.KICK)}, true)
		return ""
	return intents.kick(client, objects.ref_of(a["entity"]), _here_location())


## Shove the person the camera is looking at (R).
func shove_facing() -> String:
	var a := aim()
	if a["kind"] != "person":
		_say("nobody in view to shove", "link.nothing_to", {"verb": SliceIntents.verb(SliceIntents.SHOVE)}, true)
		return ""
	return intents.shove(client, a["entity"], _here_location())


## G: the first press picks the object looked at and starts an aim; the second
## throws it -- with `toward` null (the world's default line) while the aim
## still rests on the object, else toward the point the ray meets, in this
## place's frame, rounded to millimetres. The point is never clamped: how far a
## throw may go is the server's (step-15 §4.4).
func throw_press() -> String:
	var a := aim()
	if aiming == "":
		if a["kind"] != "object":
			_say("nothing in view to throw", "link.nothing_to", {"verb": SliceIntents.verb(SliceIntents.THROW)},
				true)
			return ""
		aiming = a["entity"]
		return ""
	var object := aiming
	aiming = ""
	var toward: Variant = null
	if a["entity"] != object and a["point"] != null:
		var w := to_world(here, a["point"])
		toward = { "x": int(w.get("x", 0)), "y": int(w.get("y", 0)) }
	return intents.throw(client, objects.ref_of(object), toward, _here_location())


## Esc during an aim drops it. Whether there was one to drop.
func cancel_aim() -> bool:
	var had := aiming != ""
	aiming = ""
	return had


## The server's offers about what the camera is looking at, for the HUD (SD-E10):
## for a person, every affordance directed at them; for an object, every complete
## affordance whose payload names it. Each `{ action, available, reason }`, in
## the server's order. Read, never computed.
func offers(a: Dictionary) -> Array:
	var out: Array = []
	var obs := client.latest if client != null else null
	if obs == null or a["entity"] == "":
		return out
	var listed: Array = obs.affordances("", a["entity"]) if a["kind"] == "person" \
		else obs.affordances_about(a["entity"]).filter(func(o): return MineWorldObservation.is_complete(o))
	for o in listed:
		out.append({ "action": String(o.get("action_type", "")), "available": bool(o.get("available", false)),
			"reason": o.get("unavailable_reason") })
	return out


func _here_location() -> Dictionary:
	return _location(here, _body_at(here))


func _unhandled_input(event: InputEvent) -> void:
	if not (event is InputEventKey and event.pressed and not event.echo) or client == null:
		return
	match (event as InputEventKey).physical_keycode:
		KEY_E: press_e()
		KEY_F: kick_facing()
		KEY_G: throw_press()
		KEY_R: shove_facing()
