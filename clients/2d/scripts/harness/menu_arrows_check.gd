extends SceneTree

## The arrow keys while a menu is open: they move through its entries and do not walk the player; the letters do walk,
## and once the menu is closed the arrows walk again (#1108). A button pressed beside the menu gives them back at the next
## left press on the world; the other mouse buttons and the wheel take nothing from an open menu. The real menu and walker, with real key events.
##
##   godot --headless --path clients/2d --script res://scripts/harness/menu_arrows_check.gd

const Town := preload("res://scripts/town.gd")
const Menu := preload("res://scripts/menu.gd")
const Walker := preload("res://scripts/walker.gd")
const PlainProjection := preload("res://scripts/projection.gd")
const ARROWS := [KEY_LEFT, KEY_RIGHT, KEY_UP, KEY_DOWN]
const LETTERS := [KEY_A, KEY_D, KEY_W, KEY_S]
const ME := "7"


## Answers every request with yes, and offers three things to do.
class World:
	extends Node
	var chosen: Array = []

	func move(_to: String, _local: Dictionary, _yaw: Variant) -> String:
		return "t"

	func input_for(_type: String) -> Dictionary:
		return {}

	func composes(_type: String) -> bool:
		return false

	func trades(_type: String) -> bool:
		return false

	func posts(_type: String) -> bool:
		return false

	func submit_offered(affordance: Dictionary) -> void:
		chosen.append(affordance["action_type"])

	func person(id: String) -> String:
		return id


var _fails := 0
var _checks := 0
var _walker: Node
var _menu: CanvasLayer
var _world := World.new()


func _init() -> void:
	_run()


func _run() -> void:
	await process_frame
	for action in Controls2D.WALK:
		if not InputMap.has_action(action):
			InputMap.add_action(action)
		for code in Controls2D.WALK[action]:
			var bound := InputEventKey.new()
			bound.physical_keycode = code
			InputMap.action_add_event(action, bound)
	root.add_child(_world)
	var town := Town.new()
	town.origins = {"street": Vector2i.ZERO}
	_walker = Walker.new()
	_walker.town = town
	_walker.intents = _world
	_walker.projection = PlainProjection.new(PlainProjection.PLAN)
	root.add_child(_walker)
	_menu = Menu.new()
	_menu.intents = _world
	_menu.walker = _walker
	_menu.readers = _world
	root.add_child(_menu)
	_walker.observe(_seen([]))
	_check(_walker.placed, "the player stands in the world")

	await _walks(ARROWS, true, "no menu, arrow")
	await _walks(LETTERS, true, "no menu, letter")
	await _open(["one", "two", "three"])
	await _walks(ARROWS, false, "menu open, arrow")
	await _walks(LETTERS, true, "menu open, letter")
	await _tap(KEY_DOWN)
	await _tap(KEY_ENTER)
	_check(_world.chosen.size() == 1 and _world.chosen[0] != "one", "an arrow and Enter choose another entry: %s" % [_world.chosen])
	_check(not _menu.is_open(), "the choice closes the menu")
	await _walks(ARROWS, true, "menu closed by a choice, arrow")
	await _open(["one"])
	_menu.close()
	await _walks(ARROWS, true, "menu closed, arrow")
	await _open([])
	await _walks(ARROWS, true, "a menu with nothing to choose, arrow")
	var button := Button.new()
	button.text = "Write a notice"
	button.position = Vector2(20, 20)
	button.size = Vector2(160, 40)
	root.add_child(button)
	await _frames(2)
	await _mouse(Vector2(60, 40), Vector2(400, 400))
	_check(button.has_focus(), "a button that was pressed and let go beside it keeps the focus")
	await _walks(ARROWS, false, "a button in focus, arrow")
	await _mouse(Vector2(400, 400), Vector2(400, 400))
	await _walks(ARROWS, true, "after a press on the world, arrow")
	await _open(["one", "two"])
	for other: Array in [[MOUSE_BUTTON_RIGHT, "right button"], [MOUSE_BUTTON_MIDDLE, "middle button"], [MOUSE_BUTTON_WHEEL_UP, "wheel up"],
			[MOUSE_BUTTON_WHEEL_DOWN, "wheel down"]]:
		await _mouse(Vector2(400, 400), Vector2(400, 400), other[0])
		_check(_menu.is_open(), "%s on the world: the menu stays open" % other[1])
		await _walks(ARROWS, false, "menu open, after the %s on the world, arrow" % other[1])
	print("menu_arrows_check: %s, %d checks" % ["PASS" if _fails == 0 else "FAIL", _checks])
	quit(1 if _fails else 0)


func _open(types: Array) -> void:
	_menu.open(ME, _seen(types), Vector2(100, 100))
	await _frames(4)


## Holds each key and looks whether the body went.
func _walks(keys: Array, expected: bool, what: String) -> void:
	for key: Key in keys:
		var from: Vector2 = _walker.body_plan
		_press(key, true)
		await _frames(12)
		_press(key, false)
		await _frames(2)
		var went: bool = _walker.body_plan.distance_to(from) > 0.01
		_check(went == expected, "%s %s: %s" % [what, OS.get_keycode_string(key), "walked" if went else "stood"])


func _tap(key: Key) -> void:
	_press(key, true)
	await _frames(2)
	_press(key, false)
	await _frames(2)


## `button` goes down at `at` and up at `until`.
func _mouse(at: Vector2, until: Vector2, button := MOUSE_BUTTON_LEFT) -> void:
	for step: Array in [[at, true], [until, false]]:
		var event := InputEventMouseButton.new()
		event.button_index = button
		event.position = step[0]
		event.global_position = step[0]
		event.pressed = step[1]
		root.push_input(event, true)
		await _frames(2)


func _press(key: Key, down: bool) -> void:
	var event := InputEventKey.new()
	event.keycode = key
	event.physical_keycode = key
	event.pressed = down
	Input.parse_input_event(event)
	Input.flush_buffered_events()


func _frames(count: int) -> void:
	for i in count:
		await process_frame


func _seen(types: Array) -> MineWorldObservation:
	return MineWorldObservation.new({
		"observer": ME,
		"self_location": {"place": {"entity": "street", "entity_type": "place"}, "local": {"x": 0, "y": 0, "z": 0}},
		"entities": [],
		"affordances": types.map(func(type: String) -> Dictionary:
			return {"action_type": type, "target": null, "payload": {}, "available": true})})


func _check(ok: bool, what: String) -> void:
	_checks += 1
	if not ok:
		_fails += 1
		print("[FAIL] ", what)
