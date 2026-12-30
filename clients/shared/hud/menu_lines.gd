## Which entries of a menu are drawn (both clients).
##
## A café with nine seats offers "sit" nine times, and from the door all nine read "Sit down — too far away". Entries
## that cannot be done now and read the same are drawn once, as the first of them. The menu keeps every entry: this
## chooses lines, not offers. Entries that can be done are all drawn, also when they read the same, because each does
## something else.
class_name MineWorldMenuLines
extends RefCounted


## The entries to draw, in their order.
static func drawn(entries: Array) -> Array:
	var said := {}
	return entries.filter(func(entry: Dictionary) -> bool:
		if entry["enabled"] and entry["available"]:
			return true
		var first := not said.has(entry["label"])
		said[entry["label"]] = true
		return first)
