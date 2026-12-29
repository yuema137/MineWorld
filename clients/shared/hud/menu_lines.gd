## Which entries of a menu are drawn, and how a line below a heading is set in (both clients).
##
## A café with nine seats offers "sit" nine times, and from the door all nine read "Sit down — too far away". Entries
## that cannot be done now and read the same are drawn once, as the first of them. The menu keeps every entry: this
## chooses lines, not offers. Entries that can be done are all drawn, also when they read the same, because each does
## something else.
class_name MineWorldMenuLines
extends RefCounted

## How far a line below a heading is set in.
const INDENT_PX := 16.0


## The entries to draw, in their order.
static func drawn(entries: Array) -> Array:
	var said := {}
	return entries.filter(func(entry: Dictionary) -> bool:
		if entry["enabled"] and entry["available"]:
			return true
		var first := not said.has(entry["label"])
		said[entry["label"]] = true
		return first)


## Sets `line` in, every row of it: spaces before the text would set in the first row alone when the text wraps.
static func indented(line: Label) -> Label:
	var room := StyleBoxEmpty.new()
	room.content_margin_left = INDENT_PX
	line.add_theme_stylebox_override("normal", room)
	return line
