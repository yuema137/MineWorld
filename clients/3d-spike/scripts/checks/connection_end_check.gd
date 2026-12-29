extends SceneTree

## The connection ends for good, and the player is told so and what became of what they had asked for (#1104), headless and
## without a server:
##
##   godot --headless --path clients/3d-spike --script res://scripts/checks/connection_end_check.gd
##
## The slice's own link and typed line, started as the slice starts them, with requests under way and a typed line waiting.
## The connection is ended as the protocol module ends it. The slice shows the last line said, on the status line and as the
## message, so that one line has to hold all of it, in both languages:
##
## 1. with nothing under way it is the plain line; 2. with one request, with two, and with a typed line waiting it says each
## of them once; 3. a request already told of when a reconnect began is not told of again; 4. the request whose own sending
## finds the connection dead is told of too; 5. an open typing field is closed, and words typed in it for somebody, or
## entered without a connection, are said to be unsent; a notice half typed is not, its form keeps it; 6. a line of talk already sent is told of like any other request, and
## its words are not repeated; 7. however long the status line gets, all of it is in the view, and no status line lies on another;
## 8. whatever is asked for without a connection, from a menu, the typing field (typed with real key events), a panel, a key
## or a seat, is said to be unsent, each time, after the end and while a reconnect runs (#1142): a second invitation too, in other
## words; the line about the end does not grow by it; 9. what one connection's end was told with is not left for the next.
##
## Prints `[FAIL] …` lines and `connection_end_check: PASS|FAIL`; exits non-zero on a failure.

## How many things the check judges: a script error that ends a part early must not read as a pass.
const JUDGED := 306
const WHY := "The world has gone home."
const SHOVE := {"action": SliceIntents.SHOVE, "target": "16", "about": ""}
const STAND := {"action": SliceIntents.STAND, "target": "", "about": ""}
## As the keys note them: a line of talk with its words, and a ball that is kicked.
const TALK := {"action": SliceIntents.TALK, "target": "16", "words": "good evening"}
const KICK := {"action": SliceIntents.KICK, "target": "31"}
const NEED := "a need: in its words — 1849 / 2000 kcal (2100 kcal a day)"
const VIEW := Vector2i(1600, 900)

var _fails := 0
var _judged := 0


func _init() -> void:
	# Deferred: during _init the root is not yet in the tree, so a node added to it would not get its _ready.
	_run.call_deferred()


func _run() -> void:
	MineWorldText.load_layers(SlicePack.select().dir)
	for language in ["en", "zh_Hans"]:
		MineWorldText.set_language(language)
		for again in [false, true]:
			await _end(language, "nothing under way", [], false, again)
			await _end(language, "one request", [SHOVE], false, again)
			await _end(language, "two requests", [SHOVE, STAND], false, again)
			await _end(language, "a typed line waiting", [], true, again)
			await _end(language, "a request and a typed line", [SHOVE], true, again)
			await _end(language, "a line of talk on its way", [TALK], false, again)
			await _end(language, "a kick and a line of talk", [KICK, TALK], false, again)
		await _end_by_sending(language)
		await _end_while_typing(language, "words for somebody", "good evening", false)
		await _end_while_typing(language, "nothing typed yet", "", false)
		await _end_while_typing(language, "words for another act", "coffee", true)
		for again in [false, true]:
			await _asked_without(language, again)
		await _a_new_connection(language)
		for before in ["", SliceIntents.TALK, _typed_act()]:
			await _end_while_a_notice_is_typed(language, before, "good evening", "a bicycle")
		await _fits(language)
	_check(_judged == JUDGED, "%d of %d things were judged" % [_judged, JUDGED])
	print("connection_end_check: %s" % ("PASS" if _fails == 0 else "FAIL"))
	await SliceQuit.when_drained(self, 0 if _fails == 0 else 1)


## The connection ends with `asked` under way and, with `typed`, a line waiting for somebody. `again`: it was lost, a reconnect
## began, and then it ended.
func _end(language: String, what: String, asked: Array, typed: bool, again: bool) -> void:
	what = "%s, %s%s" % [language, what, ", after a reconnect began" if again else ""]
	var made := _start()
	var link: SliceLink = made["link"]
	for i in asked.size():
		link.intents._pending["t%d" % i] = asked[i]
	if typed:
		(made["typing"] as SliceTalkLine).held.hold("16", "good evening")
	if again:
		link.client.reconnecting.emit(1)
	link.client.disconnect_from_world(WHY)
	var due := [MineWorldText.text("link.disconnected", {"reason": WHY})]
	for request: Dictionary in ([] if again else asked):
		due.append(MineWorldText.text("ui.result.unknown", {"action": _worded(request, link)}))
	if typed and not again:
		due.append(MineWorldText.text("ui.talk.not-sent", {"target": link.shown_label("16")}))
	_judge(what, made["said"], due)
	(made["stage"] as Node).queue_free()
	await process_frame


## A connection that died unnoticed: sending an offer is what finds out, and that offer is told of as well.
func _end_by_sending(language: String) -> void:
	var made := _start()
	var link: SliceLink = made["link"]
	link.client.state = MineWorldClient.State.SEATED
	link.intents.submit_offered(link.client, {"action_type": SliceIntents.SHOVE, "target": "16", "payload": {}, "available": true}, {})
	await process_frame
	var what := "%s, the request that finds it dead" % language
	var said: Array = made["said"]
	var ends := said.filter(func(one: Dictionary) -> bool: return one["key"] == "link.disconnected")
	_check(ends.size() == 1 and not link.client.is_seated(), "%s: the end was not found by sending: %s" % [what, said])
	if not ends.is_empty():
		_judge(what, said, [MineWorldText.text("link.disconnected", ends[0]["args"]),
			MineWorldText.text("ui.result.unknown", {"action": link._asked(SHOVE, false)})])
	(made["stage"] as Node).queue_free()
	await process_frame


## The connection ends while the typing field is open: `typed` for somebody, or with `other` for an invitation.
func _end_while_typing(language: String, what: String, typed: String, other: bool) -> void:
	what = "%s, the typing field open, %s" % [language, what]
	var made := _start()
	var link: SliceLink = made["link"]
	var talk: SliceTalkLine = made["typing"]
	if other:
		talk.ask_for({"action_type": _typed_act(), "target": "16"})
	else:
		talk.open_for("16")
	talk.line._line.text = typed
	link.client.disconnect_from_world(WHY)
	_check(not talk.is_open(), "%s: the field is still open" % what)
	var due := [MineWorldText.text("link.disconnected", {"reason": WHY})]
	var unsent := MineWorldText.text("ui.talk.not-sent", {"target": link.shown_label("16")})
	if typed != "":
		due.append(MineWorldText.text("ui.result.not-sent", {"action": _worded({"action": _typed_act(), "target": "16"}, link)})
			if other else unsent)
	_judge(what, made["said"], due)
	if typed == "":
		# Somebody still drawn can be addressed after the end.
		talk.open_for("16")
		talk.line.type_and_send("hello")
		due.append(unsent)
		_judge(what + ", then words entered", made["said"], due)
	(made["stage"] as Node).queue_free()
	await process_frame


## The connection ends while the notice board asks through the same field, which was used for the act `before` first, with the words
## `words`; the notice's own are `notice`.
func _end_while_a_notice_is_typed(language: String, before: String, words: String, notice: String) -> void:
	var made := _start()
	var link: SliceLink = made["link"]
	var talk: SliceTalkLine = made["typing"]
	if before == SliceIntents.TALK:
		talk.open_for("16")
	elif before != "":
		talk.ask_for({"action_type": before, "target": "16"})
	talk.line._line.text = words
	talk.cancel()
	var form := MineWorldNoticeForm.new(talk.line, func(_offered: Dictionary, _input: Dictionary) -> String: return "")
	form.write({"fill": {"topic": "1"}, "minutes": [1, 60], "affordance": {"action_type": _panel_act(SliceIntents.BOARD_INPUTS, "topic")}})
	_check(talk.is_open(), "%s: the notice board does not ask through the field" % language)
	talk.line._line.text = notice
	link.client.disconnect_from_world(WHY)
	_judge("%s, a notice half typed, before it %s" % [language, before if before != "" else "nothing"], made["said"],
		[MineWorldText.text("link.disconnected", {"reason": WHY})])
	(made["stage"] as Node).queue_free()
	await process_frame


## Everything a player can ask for, asked without a connection: after the end, or `trying` to connect again.
func _asked_without(language: String, trying: bool) -> void:
	var menu := SliceOfferMenu.new()
	var typed_act := _typed_act()
	var words := ["tea", "walk"]
	var answer := _panel_act(SliceIntents.TRADE_INPUTS, "incoming")
	var follow := _panel_act(SliceIntents.BOARD_INPUTS, "unfollowed")
	for one: Array in [
		["an offer of a menu", SliceIntents.SHOVE, "16", func(link: SliceLink, _talk: SliceTalkLine) -> void:
			menu.link = link
			menu.entries = [{"enabled": true, "kind": "complete", "affordance": {"action_type": SliceIntents.SHOVE,
				"target": "16", "payload": {}, "available": true}}]
			menu.choose(0)],
		["words typed for another act", typed_act, "16", func(_link: SliceLink, talk: SliceTalkLine) -> void:
			talk.ask_for({"action_type": typed_act, "target": "16"})
			await process_frame
			var word: String = words.pop_front()
			words.append(word)
			for letter in word:
				await _key(OS.find_keycode_from_string(letter.to_upper()), letter.unicode_at(0))
			_check(talk.line.typed() == word, "%s: the keys typed '%s'" % [language, talk.line.typed()])
			await _key(KEY_ENTER)
			_check(not talk.is_open(), "%s: Enter did not send what was typed" % language)],
		["an answer to a price", answer, "", func(link: SliceLink, _talk: SliceTalkLine) -> void:
			link.intents.compose_trade(link.client, {"action_type": answer}, {"proposal": 1}, {})],
		["a topic followed", follow, "", func(link: SliceLink, _talk: SliceTalkLine) -> void:
			link.intents.compose_board(link.client, {"action_type": follow}, {"topic": "1"}, {})],
		["a key", SliceIntents.SHOVE, "16", func(link: SliceLink, _talk: SliceTalkLine) -> void:
			link.intents.shove(link.client, "16", {})],
		["a seat", SliceIntents.SIT, "", func(link: SliceLink, _talk: SliceTalkLine) -> void:
			link.player_seat._carry_out({"walk": {"place": "1", "local": {}}})],
	]:
		var what := "%s, %s %s" % [language, one[0], "while a reconnect runs" if trying else "after the end"]
		var made := _start()
		var link: SliceLink = made["link"]
		made["stage"].add_child(menu)
		var due := []
		if trying:
			link.client.reconnecting.emit(1)
		else:
			link.client.disconnect_from_world(WHY)
			due.append(MineWorldText.text("link.disconnected", {"reason": WHY}))
		var before: int = made["said"].size()
		due.append(MineWorldText.text("ui.result.not-sent", {"action": _worded({"action": one[1], "target": one[2]}, link)}))
		for twice in 2:
			await one[3].call(link, made["typing"])
		_judge(what, made["said"], due)
		_check(made["said"].size() == before + 2, "%s: asked for twice and said %d times" % [what, made["said"].size() - before])
		_check(link.intents._pending.is_empty(), "%s: it is noted as sent: %s" % [what, link.intents._pending])
		if trying:
			# The line about the end takes the place of the one before, so what is asked for again is said again.
			link.client.disconnect_from_world(WHY)
			await one[3].call(link, made["typing"])
			due.append(MineWorldText.text("link.disconnected", {"reason": WHY}))
			_judge(what + ", and again after the end", made["said"], due)
		made["stage"].remove_child(menu)
		(made["stage"] as Node).queue_free()
		await process_frame
	menu.free()


## The connection ends, a new one stands, and ends as well: the second end is told of like the first.
func _a_new_connection(language: String) -> void:
	var made := _start()
	var link: SliceLink = made["link"]
	var unsent := MineWorldText.text("ui.result.not-sent", {"action": _worded(SHOVE, link)})
	var ended := MineWorldText.text("link.disconnected", {"reason": WHY})
	link.client.disconnect_from_world(WHY)
	link.intents.shove(link.client, "16", {})
	_judge("%s, the first connection" % language, made["said"], [ended, unsent])
	link._on_welcomed("visitor", "1", {})
	link.client.reconnecting.emit(1)
	link.intents.shove(link.client, "16", {})
	_judge("%s, a new connection lost" % language, made["said"], [unsent])
	link.client.state = MineWorldClient.State.SEATED
	link.client.disconnect_from_world(WHY)
	link.intents.shove(link.client, "16", {})
	_judge("%s, a new connection ended" % language, made["said"], [ended, unsent])
	(made["stage"] as Node).queue_free()
	await process_frame


## An act of a panel whose button stands in a row of the kind `row`.
func _panel_act(acts: Dictionary, row: String) -> String:
	return acts.keys().filter(func(act: String) -> bool: return acts[act]["row"].has(row))[0]


## Any act but talk that is typed in the same field.
func _typed_act() -> String:
	return SliceIntents.INPUTS.keys().filter(func(act: String) -> bool: return act != SliceIntents.TALK)[0]


func _key(code: Key, unicode := 0) -> void:
	for down in [true, false]:
		var event := InputEventKey.new()
		event.keycode = code
		event.physical_keycode = code
		event.unicode = unicode if down else 0
		event.pressed = down
		Input.parse_input_event(event)
		Input.flush_buffered_events()
	await process_frame


## What a request asked for, as the catalog words it with the name of its one subject.
func _worded(request: Dictionary, link: SliceLink) -> String:
	var subject := link.things.name_of(request["target"]) if request["target"] != "" else ""
	return MineWorldText.text("action." + request["action"], {"target": subject, "item": subject})


## The status lines of the slice, the world's among them, while the last line said grows: four requests and a typed line
## are more than one line holds.
func _fits(language: String) -> void:
	root.size = VIEW
	root.content_scale_size = VIEW
	var hud := ControlsHud.new()
	root.add_child(hud)
	hud._toast = SliceHudMessage.new()
	hud.add_child(hud._toast)
	var place := hud.add_line(MineWorldText.text("hud.place", {"place": "-"}))
	var world := hud.add_line("")
	var looking := hud.add_line(MineWorldText.text("hud.looking_at", {"who": "-"}))
	var need := hud.add_line(NEED)
	var needs := SliceNeedsHud.new()
	hud.add_child(needs)
	needs._hud = hud
	needs._show_bar(0, 600, 1000, need)
	var bar: Control = needs._bars[0]
	await _drawn()
	var stood := [looking.global_position, need.global_position, bar.global_position]
	var least := 1
	for asked: Array in [[], [SHOVE], [SHOVE, STAND, TALK], [SHOVE, STAND, TALK, KICK, SHOVE, STAND]]:
		var made := _start()
		var link: SliceLink = made["link"]
		for i in asked.size():
			link.intents._pending["t%d" % i] = asked[i]
		(made["typing"] as SliceTalkLine).held.hold("16", "good evening")
		link.client.disconnect_from_world(WHY)
		var last: Dictionary = made["said"].back()
		world.text = MineWorldText.text("hud.world", {"status": MineWorldText.text(last["key"], last["args"])})
		await _drawn()
		var what := "%s, the status line with %d requests" % [language, asked.size()]
		var at := world.get_global_rect()
		_check(Rect2(Vector2.ZERO, VIEW).encloses(at) and world.get_visible_line_count() == world.get_line_count()
			and at.size.x >= world.get_theme_font("font").get_multiline_string_size(world.text, HORIZONTAL_ALIGNMENT_LEFT,
				VIEW.x if world.autowrap_mode == TextServer.AUTOWRAP_OFF else int(at.size.x), 15).x,
			"%s: not all of it is in the view: %s, %d of %d lines" % [what, at, world.get_visible_line_count(), world.get_line_count()])
		_check(world.get_line_count() >= least, "%s: it has %d lines, fewer than a shorter text" % [what, world.get_line_count()])
		least = world.get_line_count()
		var lines: Array[Label] = [place, world, looking, need]
		for i in range(1, lines.size()):
			_check(lines[i].get_global_rect().position.y >= lines[i - 1].get_global_rect().end.y,
				"%s: status line %d lies on the one above it" % [what, i])
		_check(is_equal_approx(bar.global_position.y - need.global_position.y, SliceNeedsHud.BAR_Y_OFFSET),
			"%s: the bar at %s is not beside its need at %s" % [what, bar.global_position, need.global_position])
		print("FITS %s: %d lines, %s" % [what, world.get_line_count(), at])
		(made["stage"] as Node).queue_free()
	_check(least > 1, "%s: the longest line never needed a second one, so nothing was tried" % language)
	world.text = MineWorldText.text("hud.world.offline")
	await _drawn()
	_check([looking.global_position, need.global_position, bar.global_position] == stood,
		"%s: the lines do not go back when the long one is gone" % language)
	hud.free()


func _drawn() -> void:
	for i in 4:
		await process_frame


## The slice's link and typed line in a stage of their own, and everything the link says from here on.
func _start() -> Dictionary:
	var stage := Node3D.new()
	root.add_child(stage)
	var player := SlicePlayer.new()
	stage.add_child(player)
	var link := SliceLink.new()
	link.player = player
	link.world_root = stage
	stage.add_child(link)
	link.start("ws://127.0.0.1:9", "visitor", "", "player")
	link.client.set_process(false)
	var talk := SliceTalkLine.new(link, Theme.new())
	stage.add_child(talk)
	var said := []
	link.said.connect(func(key: String, args: Dictionary, notice: bool) -> void:
		said.append({"key": key, "args": args, "notice": notice}))
	return {"stage": stage, "link": link, "typing": talk, "said": said}


## The last line said holds each of `due` once and nothing else.
func _judge(what: String, said: Array, due: Array) -> void:
	var last: Dictionary = said.back() if not said.is_empty() else {"key": "", "args": {}, "notice": false}
	var line := MineWorldText.text(last["key"], last["args"])
	_check(due.all(func(part: String) -> bool: return line.count(part) == 1),
		"%s: the line is '%s', and each of %s is due once" % [what, line, due])
	_check(line.length() <= "".join(due).length() + 5 * due.size() and not line.contains("{") and last["notice"],
		"%s: the line says something else too: '%s'" % [what, line])
	print("SAID %s: %s" % [what, line])


func _check(ok: bool, why: String) -> void:
	_judged += 1
	if not ok:
		_fails += 1
		print("[FAIL] ", why)
