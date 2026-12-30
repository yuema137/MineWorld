extends Node

## What the client does with answers a server seldom gives, against the stub that gives them (`client_2d.rs`).
##
## `--drive=plain-answers`: the requests are answered with the plain word `unavailable`, as a world without the action
## answers, and with things no server says yet. A place is clicked five times, then a walk key is held: each has to be
## asked for, so no answer may leave the walker waiting.
##
## `--drive=held-walks`: a walk to a clicked place is refused by the request budget and held. The player then opens the
## menu, opens the settings, or sits down, and the walk is dropped; when nothing else is done, it is asked for again.
##
## `--drive=other-walk`: a click on a seat out of reach asks for the walk there, the sit to follow. The walk is dropped by
## the settings, or replaced at once, and the player goes to somebody through a message's "walk to" button: nothing is sat
## on at its end. Left alone, a click on the seat does end in the sit.
##
## `--drive=refused-walk`: a place is clicked and, before the answer, a seat out of reach. The first walk is refused; the
## one to the seat is walked and does end in the sit.
##
## The stub's record of the requests is the oracle. The client says what it told the player as `TOAST` lines.

const ANSWER_S := 5.0
## Longer than the budget's wait in the stub (300 ms).
const SETTLED_S := 1.0
## The stub's sit point.
const SEAT := "stool"

var drive: Node
var app: Node
var _answers := 0


func _ready() -> void:
	app.link.client.resolved.connect(func(_token: String, _action: String, _result: Variant) -> void: _answers += 1)
	app.link.refused.connect(func(_code: String, _token: String, _detail: String) -> void: _answers += 1)


func plain() -> void:
	for metres: float in [1.0, 2.0, 3.0, 4.0, 5.0]:
		await _click(metres)
	var before := _answers
	Input.action_press("move_right")
	await _answered(before, "a key")
	Input.action_release("move_right")
	await drive._seconds(SETTLED_S)
	drive._check(not app.walker.is_walking(), "no walk is waited for", "")


func held() -> void:
	await _click(1.0)
	app.open_menu(app.latest.observer())
	drive._check(app.menu.is_open(), "the menu opens", "")
	await drive._seconds(SETTLED_S)
	app.menu.close()
	await _click(2.0)
	app.settings_menu.open()
	await drive._seconds(SETTLED_S)
	app.settings_menu.close()
	await drive._seconds(SETTLED_S)
	await _click(3.0)
	# what a click on a seat in reach leads to; the stub answers any act, so its name is not the world's
	app._carry_out({"submit": {"action_type": "take-seat", "target": null, "available": true, "unavailable_reason": null,
		"payload": {"schema": {"type_id": "take-seat", "version": 1}, "payload": {}}}})
	await drive._seconds(SETTLED_S)
	await _click(4.0)
	await drive._seconds(SETTLED_S)


func other_walk() -> void:
	var person: Dictionary = app.latest.affordances().filter(func(offer: Dictionary) -> bool:
		return offer.get("target") != null)[0]
	for settings: bool in [true, false]:
		var before := _answers
		app.intents.submit_offered(person)
		await _answered(before, "what is asked of somebody out of reach")
		await drive._seconds(0.2)
		app._on_sit_clicked(SEAT)
		if settings:
			app.settings_menu.open()
			app.settings_menu.close()
		before = _answers
		_press_last_message()
		await _answered(before, "the walk to them")
		await drive._seconds(SETTLED_S)
	app._on_sit_clicked(SEAT)
	await drive._seconds(SETTLED_S)


func refused_walk() -> void:
	var before := _answers
	app.walker.walk_to(app.walker.body_place, app.walker.accepted_plan + Vector2(1.0, 0.0))
	drive._check(await drive._until(func() -> bool: return app.walker._token != "", ANSWER_S), "the walk is asked for", "")
	drive._check(_answers == before, "the seat is clicked before the answer", "")
	app._on_sit_clicked(SEAT)
	await _answered(before, "the first walk")
	await drive._seconds(SETTLED_S)


func _press_last_message() -> void:
	var buttons: Array[Node] = app.toasts.find_children("*", "Button", true, false).filter(func(button: Node) -> bool:
		return not button.is_queued_for_deletion())
	drive._check(not buttons.is_empty(), "the message offers the walk", "")
	if not buttons.is_empty():
		(buttons.back() as Button).pressed.emit()


## Clicks a point this far along the room, and waits for the answer.
func _click(metres: float) -> void:
	var before := _answers
	app.walker.walk_to(app.walker.body_place, app.walker.accepted_plan + Vector2(metres, 0.0))
	await _answered(before, "a click at %.0f m" % metres)


func _answered(before: int, what: String) -> void:
	drive._check(await drive._until(func() -> bool: return _answers > before, ANSWER_S), "%s is answered" % what, "")
