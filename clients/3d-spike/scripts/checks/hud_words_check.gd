extends SceneTree

## The words of the status line and the menus (#1082), headless:
##
## - W-1 the `looking at` line names only what has a key, so two things to give are not the same word twice;
## - W-2 an act offered before anything is chosen for it is worded without a gap, in both languages;
## - W-3 a place is called what the world calls it, also once it is out of view, and its tags when it has no name;
## - W-4 a toast stands clear of the typed line.
##
##   godot --headless --path clients/3d-spike --script res://scripts/checks/hud_words_check.gd
##
## Prints `[FAIL] …` lines and `hud_words_check: PASS|FAIL`; exits non-zero on a failure.

const VIEW := Vector2i(1600, 900)
const Main := preload("res://scripts/slice/slice_main.gd")
## A message as long as a refusal gets.
## How many things the check judges: a script error that ends a part early must not read as a pass.
const JUDGED := 53
## An act without a key: only the menus list it.
const KEYLESS := "an-act-without-a-key"
const LONG := "Not posted: the notice is longer than this world allows, and you have posted three today"

var _fails := 0
var _judged := 0


func _init() -> void:
	# Deferred: during _init the root is not yet in the tree, so a node added to it would not get its _ready.
	_run.call_deferred()


func _run() -> void:
	root.size = VIEW
	root.content_scale_size = VIEW
	MineWorldText.load_layers(SlicePack.select().dir)
	for language in ["en", "zh_Hans"]:
		MineWorldText.set_language(language)
		_acts(language)
	MineWorldText.set_language("en")
	_looking()
	_places()
	await _toast()
	_check(_judged == JUDGED, "%d of %d things were judged" % [_judged, JUDGED])
	print("hud_words_check: %s" % ("PASS" if _fails == 0 else "FAIL"))
	await SliceQuit.when_drained(self, 0 if _fails == 0 else 1)


func _looking() -> void:
	var offers := [_offer(SliceIntents.TALK), _offer(KEYLESS), _offer(SliceIntents.SHOVE), _offer(KEYLESS), _offer(KEYLESS)]
	var line: String = Main.looking_words("Grace Liu", offers)
	_check(line == "looking at: Grace Liu  —  E talk to · R shove", "W-1: the line reads '%s'" % line)
	line = Main.looking_words("Grace Liu", [_offer(KEYLESS)])
	_check(line == "looking at: Grace Liu", "W-1: with nothing on a key the line reads '%s'" % line)


func _offer(action: String) -> Dictionary:
	return {"action": action, "available": true, "reason": null}


## Every act of the seller table, offered before a thing is chosen. `client_trade` reads the whole menu of a real server.
func _acts(language: String) -> void:
	var things := SliceThings.new(null)
	for act: String in SliceIntents.TRADE_INPUTS:
		var said := things.action_label(act, "", "")
		_check(said != "" and said == MineWorldText.text("action." + MineWorldText.act_code(act, {"item": ""})),
			"W-2 %s: %s has words" % [language, act])
		var bare := String(TranslationServer.translate("action." + act))
		_check(not bare.contains("{") or MineWorldText.has("action." + act + ".unnamed"),
			"W-2 %s: '%s' would show a gap" % [language, bare])
		_check(not said.contains("  ") and said == said.strip_edges() and not said.contains("{"),
			"W-2 %s: a gap in '%s'" % [language, said])


func _places() -> void:
	var names := MineWorldPlaceNames.new()
	var studio := _seen("9", ["desks", "atelier"], {"name": "Brightwork Studio", "forms": {"zh_Hans": "明工工作室"}})
	names.learn(studio)
	_check(names.words(studio, "9") == "Brightwork Studio", "W-3: in the studio: '%s'" % names.words(studio, "9"))
	var street := _seen("2", ["quay"], {})
	names.learn(street)
	_check(names.words(street, "9") == "Brightwork Studio", "W-3: from the street: '%s'" % names.words(street, "9"))
	MineWorldText.set_language("zh_Hans")
	_check(names.words(street, "9") == "明工工作室", "W-3: in Chinese: '%s'" % names.words(street, "9"))
	MineWorldText.set_language("en")
	_check(names.words(street, "2") == "quay", "W-3: a place without a name: '%s'" % names.words(street, "2"))
	_check(names.words(street, "3", ["tearoom"]) == "tearoom", "W-3: tags seen before: '%s'" % names.words(street, "3", ["tearoom"]))
	_check(names.words(street, "4") == "", "W-3: a place never told of: '%s'" % names.words(street, "4"))
	names.reset()
	_check(names.words(street, "9") == "", "W-3: another world forgets: '%s'" % names.words(street, "9"))


func _seen(place: String, tags: Array, name: Dictionary) -> MineWorldObservation:
	var here := {"place": {"entity": place, "entity_type": "place"}, "local": {"x": 0, "y": 0, "z": 0}, "facing": null}
	var told := [] if name.is_empty() else [{"component_type": "display-name", "entity": place, "payload": name, "schema_version": 1}]
	return MineWorldObservation.new({"observer": "7", "at": 100, "self_location": here, "relations": [], "events": [],
		"affordances": [], "entities": [{"id": place, "entity_type": "place", "tags": tags, "components": told}]})


func _toast() -> void:
	var hud := ControlsHud.new()
	root.add_child(hud)
	hud._build_toast()
	var line := MineWorldLineInput.new(SliceHudPanel.THEME)
	root.add_child(line)
	await process_frame
	line.ask("Your notice on news.street", PackedStringArray(["60", "120"]), Callable())
	hud.toast(LONG)
	for i in 4:
		await process_frame
	var toast := hud._toast.get_global_rect()
	var box := line._box.get_global_rect()
	_check(toast.has_area() and box.has_area() and not toast.intersects(box), "W-4: the toast at %s, the line at %s" % [toast, box])
	_check(Rect2(Vector2.ZERO, Vector2(VIEW)).encloses(toast), "W-4: the toast leaves the view: %s" % toast)
	hud.free()
	line.free()


func _check(ok: bool, what: String) -> void:
	_judged += 1
	if not ok:
		_fails += 1
		print("[FAIL] ", what)
