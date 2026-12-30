## A line below a heading, set in: what you have (3D) and the notices of a board (both clients).
##
## Spaces before the text would set in its first row alone; the others would start further left when the text wraps.
class_name MineWorldIndent
extends RefCounted

const INDENT_PX := 16.0


static func indented(line: Label) -> Label:
	var room := StyleBoxEmpty.new()
	room.content_margin_left = INDENT_PX
	line.add_theme_stylebox_override("normal", room)
	return line


## For the checks: where each row of `line`, as drawn, starts from the left.
static func row_starts(line: Label) -> PackedFloat32Array:
	var starts := PackedFloat32Array()
	var below := -1.0
	for i in line.text.length():
		var at := line.get_character_bounds(i)
		if at.size.x > 0.0 and at.position.y > below:
			below = at.position.y
			starts.append(at.position.x)
	return starts
