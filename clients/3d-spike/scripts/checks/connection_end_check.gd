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
## of them once; 3. a request already told of when a reconnect began is not told of again.
##
## Prints `[FAIL] …` lines and `connection_end_check: PASS|FAIL`; exits non-zero on a failure.

## How many things the check judges: a script error that ends a part early must not read as a pass.
const JUDGED := 40
const WHY := "The world has gone home."
const SHOVE := {"action": "shove", "target": "16", "about": ""}
const STAND := {"action": "stand", "target": "", "about": ""}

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
	_check(_judged == JUDGED, "%d of %d things were judged" % [_judged, JUDGED])
	print("connection_end_check: %s" % ("PASS" if _fails == 0 else "FAIL"))
	await SliceQuit.when_drained(self, 0 if _fails == 0 else 1)


## The connection ends with `asked` under way and, with `typed`, a line waiting for somebody. `again`: it was lost, a reconnect
## began, and then it ended.
func _end(language: String, what: String, asked: Array, typed: bool, again: bool) -> void:
	what = "%s, %s%s" % [language, what, ", after a reconnect began" if again else ""]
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
	for i in asked.size():
		link.intents._pending["t%d" % i] = asked[i]
	if typed:
		talk.held.hold("16", "good evening")
	var said := []
	link.said.connect(func(key: String, args: Dictionary, notice: bool) -> void:
		said.append({"key": key, "args": args, "notice": notice}))
	if again:
		link.client.reconnecting.emit(1)
	link.client.disconnect_from_world(WHY)
	var last: Dictionary = said.back() if not said.is_empty() else {"key": "", "args": {}, "notice": false}
	var line := MineWorldText.text(last["key"], last["args"])
	var due := [MineWorldText.text("link.disconnected", {"reason": WHY})]
	for request: Dictionary in ([] if again else asked):
		due.append(MineWorldText.text("ui.result.unknown", {"action": link._asked(request, false)}))
	if typed and not again:
		due.append(MineWorldText.text("ui.talk.not-sent", {"target": link.shown_label("16")}))
	_check(due.all(func(part: String) -> bool: return line.count(part) == 1),
		"%s: the line is '%s', and each of %s is due once" % [what, line, due])
	_check(line.length() <= "".join(due).length() + 5 * due.size() and not line.contains("{") and last["notice"],
		"%s: the line says something else too: '%s'" % [what, line])
	print("SAID %s: %s" % [what, line])
	stage.queue_free()
	await process_frame


func _check(ok: bool, why: String) -> void:
	_judged += 1
	if not ok:
		_fails += 1
		print("[FAIL] ", why)
