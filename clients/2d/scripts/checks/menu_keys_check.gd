extends SceneTree

## Enter in the 2D client does only an act the player went to (#1082), under real key events, headless:
##
##   godot --headless --path clients/2d --script res://scripts/checks/menu_keys_check.gd
##
## The real menu and typed line; a price is typed in the same line. Between two keys the world words an entry of the
## open menu anew, and the menu draws itself again. The 3D menu has the same check.

const Menu := preload("res://scripts/menu.gd")
const Intents := preload("res://scripts/intents.gd")
const ME := "9"

var _fails := 0
var _chosen: Array = []
var _menu: CountingMenu


class Names:
	extends RefCounted

	func person(id: String) -> String:
		return id

	func thing(id: String) -> String:
		return id


## Says which act was chosen, and sends nothing.
class CountingMenu:
	extends Menu

	var chosen: Array

	func choose(index: int) -> void:
		var offered: Dictionary = entries[index]["affordance"]
		chosen.append(" ".join([offered["action_type"], offered["payload"].get("choice", "")]).strip_edges())


func _init() -> void:
	_run.call_deferred()


func _run() -> void:
	_menu = CountingMenu.new()
	_menu.chosen = _chosen
	_menu.intents = Intents.new()
	_menu.readers = Names.new()
	root.add_child(_menu)
	await _entries()
	await _vote()
	await _same_line()
	await _typed_line()
	print("menu_keys_check: %s" % ("PASS" if _fails == 0 else "FAIL"))
	_menu.intents.free()
	_menu.free()
	quit(0 if _fails == 0 else 1)


func _entries() -> void:
	_open(["a", "b", "c", "d"])
	await process_frame
	await _key(KEY_ENTER)
	_chose(["act-a"], "a menu just opened has its first act under Enter")
	await _key(KEY_DOWN)
	await _key(KEY_DOWN)
	await _reword(["a", "b", "c", "d"], 1)
	await _key(KEY_ENTER)
	_chose(["act-c"], "the act the player went to keeps the keys when the words change")
	await _reword(["b", "c", "d"], 2)
	await _key(KEY_ENTER)
	_chose(["act-c"], "also when an act above it is gone")
	await _reword(["a", "b", "d"], 3)
	await _key(KEY_ENTER)
	_chose([], "when that act itself is gone, Enter does no other")
	await _key(KEY_DOWN)
	_chose([], "an arrow key then does nothing")
	await _key(KEY_ENTER)
	_chose(["act-a"], "but gives the keys to the first act")
	await _key(KEY_DOWN)
	await _key(KEY_ENTER)
	_chose(["act-b"], "and from there every act can be reached")
	var beside := Button.new()
	root.add_child(beside)
	beside.grab_focus()
	await _reword(["a", "b", "d"], 4)
	_check(beside.has_focus(), "a button beside the menu keeps the keys")
	beside.free()
	_menu.close()


## Two offers that differ in their payload alone.
func _vote() -> void:
	_open(["vote yes", "vote no", "a"])
	await process_frame
	await _key(KEY_DOWN)
	await _reword(["vote yes", "vote no", "b"], 7)
	await _key(KEY_ENTER)
	_chose(["act-vote no"], "who went to 'no' does not vote yes when another entry changes")
	_menu.close()


## Nine seats too far away are one line; seats in reach are a line each. The menu's report keeps every offer.
func _same_line() -> void:
	var far := range(9).map(func(i: int) -> String: return "far %d" % i)
	_open(far + ["a"])
	await process_frame
	_check(_lines() == 2 and _menu.entries.size() == 10, "nine seats too far away are one line: %d lines, %d entries"
		% [_lines(), _menu.entries.size()])
	await _key(KEY_DOWN)
	await _key(KEY_ENTER)
	_chose(["act-a"], "and the next arrow key reaches the act below them")
	_open(["near 1", "near 2", "a"])
	await process_frame
	_check(_lines() == 3, "seats in reach are a line each: %d lines" % _lines())
	await _key(KEY_DOWN)
	await _key(KEY_ENTER)
	_chose(["act-near 2"], "and the second is another seat than the first")
	_menu.close()


func _lines() -> int:
	return _menu._list.get_children().filter(func(line: Node) -> bool:
		return line is Button and not line.is_queued_for_deletion()).size()


func _typed_line() -> void:
	var line := MineWorldLineInput.new()
	root.add_child(line)
	await process_frame
	_open(["a", "b", "c", "d"])
	await process_frame
	var said := []
	line.ask("", PackedStringArray(), func(text: String) -> void: said.append(text))
	await _key(KEY_2, 50)
	await _reword(["a", "b"], 5)
	await _key(KEY_5, 53)
	await _key(KEY_ENTER)
	_check(said == ["25"], "a price typed beside an open menu arrives whole, said %s" % [said])
	_chose([], "and Enter does no act of the menu")
	line.free()
	_menu.close()


func _open(acts: Array) -> void:
	_menu.open(ME, _seen(acts, 0), Vector2(100, 100))


## The world's next answer: these acts, in new words.
func _reword(acts: Array, words: int) -> void:
	_menu.refresh(_seen(acts, words))
	for i in 2:
		await process_frame


func _seen(acts: Array, words: int) -> MineWorldObservation:
	var here := {"place": {"entity": "1", "entity_type": "place"}, "local": {"x": 0, "y": 0, "z": 0}, "facing": null}
	return MineWorldObservation.new({"observer": ME, "at": 100, "self_location": here,
		"entities": [{"id": ME, "entity_type": "person", "location": here, "tags": [], "components": []}],
		"relations": [], "events": [], "affordances": acts.map(func(act: String) -> Dictionary:
			return {"action_type": "act-" + act.get_slice(" ", 0), "target": null,
				"payload": {"choice": act.get_slice(" ", 1)} if " " in act else {},
				"available": " " in act and not act.begins_with("far "),
				"unavailable_reason": "reason-%d" % words})})


func _key(code: Key, unicode: int = 0) -> void:
	for down in [true, false]:
		var event := InputEventKey.new()
		event.keycode = code
		event.physical_keycode = code
		event.unicode = unicode if down else 0
		event.pressed = down
		Input.parse_input_event(event)
		Input.flush_buffered_events()
	await process_frame


func _chose(acts: Array, what: String) -> void:
	_check(_chosen == acts, "%s, chose %s" % [what, _chosen])
	_chosen.clear()


func _check(ok: bool, what: String) -> void:
	print("[PASS] " if ok else "[FAIL] ", what)
	if not ok:
		_fails += 1
