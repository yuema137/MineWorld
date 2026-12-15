extends SceneTree

## 3D-UP T-4's 2D column (N3; `tools/cli/tests/layout_coverage.rs`): how the 2D client's town layout
## (`scripts/town.gd`) places every place of each recorded world, from the same recorded observations the
## 3D audit reads. For each `<world>.json` under `--fixtures` (an array of observations, one per place) and
## each place `P` it prints:
##
##   AUDIT2D {"world":…,"place":…,"first":"shape|placed|none","entered":"shape|placed|none","from":…}
##
## `first`: a fresh layout learns only P's observation (a seat that starts in P). `entered`: a fresh layout
## learns a neighbour's observation, then P's (a seat that walks in from there; the first neighbour that
## has a recording). `shape` means placed and drawn from its disclosed `place-shape`, `placed` placed at the
## pack's size without one, and `none` not placed. Then `all 2d layout-audit checks pass` when every place
## is placed both ways.
##
##   godot --headless --path clients/2d --script res://scripts/harness/layout_audit.gd -- --fixtures=<dir>

const Town := preload("res://scripts/town.gd")


func _init() -> void:
	var directory := ""
	for argument in OS.get_cmdline_user_args():
		if argument.begins_with("--fixtures="):
			directory = argument.trim_prefix("--fixtures=")
	var fails := 0
	var files := DirAccess.get_files_at(directory)
	files.sort()
	for file in files:
		if not file.ends_with(".json"):
			continue
		var world := file.trim_suffix(".json")
		var parsed: Variant = JSON.parse_string(FileAccess.get_file_as_string(directory.path_join(file)))
		if typeof(parsed) != TYPE_ARRAY:
			printerr("AUDIT2D %s: not an array of observations" % file)
			quit(1)
			return
		var by_place := {}
		for frame in parsed:
			var o := MineWorldObservation.new(frame)
			if o.place() != "" and not by_place.has(o.place()):
				by_place[o.place()] = o
		for place in by_place:
			var first := _drawn([by_place[place]], place)
			var from := ""
			for p in (by_place[place] as MineWorldObservation).component(place, "passages").get("leads_to", []):
				var to := String(p.get("to", {}).get("entity", "")) if typeof(p) == TYPE_DICTIONARY else ""
				if by_place.has(to):
					from = to
					break
			var entered := _drawn([by_place[from], by_place[place]], place) if from != "" else "none"
			print("AUDIT2D %s" % JSON.stringify({"world": world, "place": place, "first": first,
				"entered": entered, "from": from}))
			if first == "none" or entered == "none":
				fails += 1
	print("all 2d layout-audit checks pass" if fails == 0 else "%d 2D LAYOUT-AUDIT CHECKS FAILED" % fails)
	quit(0 if fails == 0 else 1)


## How a fresh town layout places `place` after learning `observations` in order.
static func _drawn(observations: Array, place: String) -> String:
	var town = Town.new()
	town.reset("audit")
	for o in observations:
		town.learn(o)
	if not town.origins.has(place):
		return "none"
	return "shape" if town.shapes.has(place) else "placed"
