## Which entry of a menu has the keyboard focus, across the menu's redraws (#1082).
##
## A menu draws its entries anew whenever the world words them differently, also while the player types a price
## beside it or reads another panel. Enter does the act that has the focus, so a redraw must never move it to an act
## the player did not go to:
##
##   opened   the first entry that can be chosen gets the focus
##   redrawn  the act that had it gets it back; nobody does when that act is gone or the focus was elsewhere
##   arrow    while nobody has it, an arrow key gives it to the first entry that can be chosen, and does nothing else
##
## Two offers may differ in their payload alone, as "yes" and "no" to one ballot do, so the payload is part of the act.
class_name MineWorldMenuKeys
extends RefCounted

const ACT := &"act"

var _list: Container
var _opening := false
var _act: Variant = null
var _next: Control = null


func _init(list: Container) -> void:
	_list = list


## The menu opens: call it before it is drawn.
func opened() -> void:
	_opening = true
	_act = null


## Whether what is drawn now is the menu's opening, not a redraw.
func is_opening() -> bool:
	return _opening


## Before the old entries are taken out of the list.
func redraw() -> void:
	_next = null
	for child in _list.get_children():
		if (child as Control).has_focus() and not child.is_queued_for_deletion():
			_act = child.get_meta(ACT, null)


## `button` was drawn for `entry`, a menu's record of one act.
func drew(button: Button, entry: Dictionary) -> void:
	var act := [entry["action_type"], entry["target"], entry["affordance"].get("payload"), entry["kind"] == "aim"]
	button.set_meta(ACT, act)
	if _next == null and (entry["enabled"] if _opening else act == _act):
		_next = button


## All entries are drawn.
func drawn() -> void:
	if _next != null:
		MineWorldLateFocus.give(_next)
	# With the focus, not before it: a second redraw in this frame still has to know.
	_settle.call_deferred()


## Whether `event` was an arrow key that gave the focus to an entry. Godot moves the focus only from what has it.
func arrow(event: InputEvent) -> bool:
	if not (event.is_action_pressed("ui_down") or event.is_action_pressed("ui_up")) \
			or _list.get_viewport().gui_get_focus_owner() != null:
		return false
	for child in _list.get_children():
		if child is Button and not child.disabled and not child.is_queued_for_deletion():
			child.grab_focus()
			return true
	return false


func _settle() -> void:
	_opening = false
	_act = null
