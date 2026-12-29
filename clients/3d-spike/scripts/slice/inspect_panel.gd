class_name SliceInspectPanel
extends CanvasLayer

## The inspect panel (S30-f §5.9): while the inspect control is held, every phrase the world disclosed
## about the person aimed at (the inspect list), or my own sheet when nobody is aimed at. The lines are
## `MineWorldAttributes`' output only: server phrases, selected and listed, never worded or decided here.

var _box: SliceHudPanel
var _title: Label
var _lines: VBoxContainer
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
	column.add_child(_lines)
	add_child(_box)
	_box.visible = false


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
