## Which entry of a menu has the keyboard focus, across the menu's redraws (#1082).
##
## A menu draws its entries anew whenever the world words them differently, also while the player types a price
## beside it or reads another panel. Enter does the act that has the focus, so a redraw must never move it to an act
## the player did not go to:
##
##   opened   the first entry that can be chosen gets the focus
##   redrawn  the act that had it gets it back; nobody does when that act is gone or the focus was elsewhere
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


## Before the old entries are taken out of the list.
func redraw() -> void:
	_next = null
	for child in _list.get_children():
		if (child as Control).has_focus() and not child.is_queued_for_deletion():
			_act = child.get_meta(ACT, null)


## `button` was drawn for `entry`, a menu's record of one act.
func drew(button: Button, entry: Dictionary) -> void:
	var act := [entry["action_type"], entry["target"], entry["about"], entry["kind"] == "aim"]
	button.set_meta(ACT, act)
	if _next == null and (entry["enabled"] if _opening else act == _act):
		_next = button


## All entries are drawn.
func drawn() -> void:
	if _next != null:
		MineWorldLateFocus.give(_next)
	# With the focus, not before it: a second redraw in this frame still has to know.
	_settle.call_deferred()


func _settle() -> void:
	_opening = false
	_act = null
