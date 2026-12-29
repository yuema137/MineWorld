## A panel's content as tall as it is, until it would leave the view at the bottom; from there it scrolls
## (#1048). Godot's `ScrollContainer` has no height of its own, so this gives it one: the content's, or the room
## left below where the panel stands. Both clients' notice boards draw in it.
class_name MineWorldFittedScroll
extends ScrollContainer

## The room kept free below the content: the panel's own margin and a gap to the edge of the view.
const BELOW_PX := 24.0

var content: Control


func _init(a_content: Control) -> void:
	content = a_content
	horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	# The bar's room is kept while nothing scrolls, so the width does not depend on the height.
	vertical_scroll_mode = ScrollContainer.SCROLL_MODE_RESERVE
	# The arrow keys go from line to line: the line they reach is scrolled into sight.
	follow_focus = true
	content.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	add_child(content)


func _ready() -> void:
	# Deferred: a wrapped label knows its height only once it has its width.
	content.minimum_size_changed.connect(fit, CONNECT_DEFERRED)
	get_viewport().size_changed.connect(fit, CONNECT_DEFERRED)
	visibility_changed.connect(fit, CONNECT_DEFERRED)


## Called by itself when the content or the view changes; a client that moves the panel calls it too.
func fit() -> void:
	if not is_visible_in_tree():
		return
	var room := get_viewport().get_visible_rect().size.y - global_position.y - BELOW_PX
	custom_minimum_size.y = minf(content.get_combined_minimum_size().y, room)


## How many pixels of the content's height do not fit. A panel that chooses its place by its height adds them: the
## height drawn depends on the place, and the two would push each other to and fro.
func cut_off() -> float:
	return maxf(content.get_combined_minimum_size().y - custom_minimum_size.y, 0.0)


## For the harnesses: scrolls `control` into sight and clicks it with the mouse, through the engine's input.
func click(control: Control) -> void:
	ensure_control_visible(control)
	for i in 2:
		await get_tree().process_frame
	var at := get_viewport().get_screen_transform() * control.get_global_rect().get_center()
	for pressed: Variant in [null, true, false]:
		var event: InputEventMouse = InputEventMouseMotion.new() if pressed == null else InputEventMouseButton.new()
		event.position = at
		event.global_position = at
		if event is InputEventMouseButton:
			(event as InputEventMouseButton).button_index = MOUSE_BUTTON_LEFT
			(event as InputEventMouseButton).pressed = pressed
		Input.parse_input_event(event)
		await get_tree().process_frame


## For the harnesses: how many of the content's lines and buttons there are, and how many can be scrolled fully
## into sight. Leaves the content where it was.
func scrolled_into_sight() -> Dictionary:
	var before := scroll_vertical
	var reached := 0
	for child: Control in content.get_children():
		ensure_control_visible(child)
		await get_tree().process_frame
		await get_tree().process_frame
		var seen := get_global_rect().grow(1.0)
		var at := child.get_global_rect()
		if at.position.y >= seen.position.y and at.end.y <= seen.end.y:
			reached += 1
	scroll_vertical = before
	return {"lines": content.get_child_count(), "reached": reached}
