## The keyboard focus for a control that was only just built, once the frame is laid out (#1082).
##
## By then the control may be hidden again: the player chose an act in the frame in which the menu was drawn, and
## the typed line is open. A hidden control can still take the focus in Godot, and the player's letters would go to
## a button nobody sees. So it takes the focus only while it is visible, and never from a line that is being typed.
class_name MineWorldLateFocus
extends RefCounted


static func give(control: Control) -> void:
	_give.call_deferred(control.get_instance_id())


static func _give(id: int) -> void:
	var control := instance_from_id(id) as Control
	if control == null or not control.is_visible_in_tree():
		return
	var typed_in := control.get_viewport().gui_get_focus_owner() as LineEdit
	if typed_in == null or not typed_in.is_visible_in_tree():
		control.grab_focus()
