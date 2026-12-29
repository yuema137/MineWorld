class_name SliceInspectPanel
extends CanvasLayer

## The inspect panel (S30-f §5.9): while the inspect control is held, every phrase the world disclosed
## about the person aimed at (the inspect list), or my own sheet when nobody is aimed at. The lines are
## `MineWorldAttributes`' output only: server phrases, selected and listed, never worded or decided here.

## One notch of the wheel: three lines.
const WHEEL_PX := 60

## Whether the mouse turns the view now. The check sets it: without a display the mouse cannot be captured.
var mouse_looks := func() -> bool: return Input.mouse_mode == Input.MOUSE_MODE_CAPTURED
var _box: SliceHudPanel
var _title: Label
var _lines: VBoxContainer
## Holds the lines. The mouse is the camera's while the panel is shown, so the wheel scrolls it wherever the mouse is.
var _scroll: MineWorldFittedScroll
## The lines shown now, for the probe; empty while hidden.
var shown := PackedStringArray()


func _ready() -> void:
	layer = 104
	# At the right: the person looked at is in the middle, the status lines are at the left (#1074).
	_box = SliceHudPanel.new(func(box: Vector2, view: Vector2) -> Vector2: return Vector2(view.x - box.x, 0.0))
	var column := VBoxContainer.new()
	_box.add_child(column)
	_title = Label.new()
	_title.add_theme_font_size_override("font_size", 16)
	column.add_child(_title)
	_lines = VBoxContainer.new()
	_scroll = MineWorldFittedScroll.new(_lines)
	column.add_child(_scroll)
	_box.scrolls(_scroll)
	add_child(_box)
	_box.visible = false


## With the mouse free, the wheel is the engine's, for the panel under the pointer.
func _input(event: InputEvent) -> void:
	var wheel := event as InputEventMouseButton
	if wheel == null or not wheel.pressed or not _box.visible or not mouse_looks.call():
		return
	var way := int(wheel.button_index == MOUSE_BUTTON_WHEEL_DOWN) - int(wheel.button_index == MOUSE_BUTTON_WHEEL_UP)
	if way != 0:
		_scroll.scroll_vertical += way * WHEEL_PX
		get_viewport().set_input_as_handled()


func boxes() -> Array[SliceHudPanel]:
	return [_box]


## Shows `lines` under `title`; nothing to show hides the panel.
func present(title: String, lines: PackedStringArray) -> void:
	var wanted := not lines.is_empty()
	if lines == shown and _box.visible == wanted:
		return
	shown = lines
	_title.text = title
	for child in _lines.get_children():
		# Out at once, or for one frame the panel is as tall as the old and the new lines together.
		_lines.remove_child(child)
		child.queue_free()
	for line in lines:
		var row := Label.new()
		row.text = line
		row.add_theme_font_size_override("font_size", 14)
		_lines.add_child(row)
		SliceHudPanel.wrap(row)
	_box.visible = wanted


func hide_panel() -> void:
	shown = PackedStringArray()
	_box.visible = false


## What the panel lists for `observation`: the inspect list of `aimed` (a person's id), or my own sheet
## when `aimed` is "".
static func lines_for(observation: MineWorldObservation, aimed: String) -> PackedStringArray:
	if observation == null:
		return PackedStringArray()
	# In the player's language when the world offers it (S30-k), English otherwise.
	var language := MineWorldText.language()
	if aimed == "":
		var me := observation.entity(observation.observer())
		return MineWorldAttributes.sheet(MineWorldAttributes.blocks(me),
			MineWorldAttributes.reading_of(me, language))
	var seen := observation.entity(aimed)
	return MineWorldAttributes.inspect(MineWorldAttributes.blocks(seen),
		MineWorldAttributes.reading_of(seen, language))
