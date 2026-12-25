## `--slice-layout-audit` (3D-UP T-4, `.structured-coding/plans/mvp0/pr-3d-undrawn-seat-place.md` §5, C3): the
## coverage audit, offline. The scene this run's depiction builds (`--world-key=`) supplies the drawn doors
## and entries. `--layout-audit-file=<path>` is a JSON array of observations exactly as the server sent them,
## one per place (`tools/cli/tests/layout_coverage.rs` records them). For each place `P` it prints:
##
##   AUDIT {"world":…,"place":…,"tags":[…],"first":<drawn_as|none>,"entered":<drawn_as|none>,"from":…,
##          "shape":true|false}
##
## `first`: a fresh `SliceLayout` learns only P's observation (the seat starts in P, R-2). `entered`: a fresh
## layout learns a neighbour's observation, then P's (the seat walks in from there, R-1 and doorway
## coincidence); the first neighbour with a recording that draws P is reported, else the first one tried.
## `shape`: P's observation discloses a `place-shape`. A binding counts as drawn only when something draws
## it: a ROOM (the depiction's room), the STREET, or a SHELL (`SliceShells`). A `door` binding draws nothing
## behind its door, origin or not, so it is reported and counts as not drawn (the primary's planted mutant
## on #854: a closed door bound `door` again passed while this audit read only `is_drawn`). Then `all
## layout-audit checks pass` when every place with a shape is drawn both ways; a place without one is listed, not failed (§3.1: "not drawn by this
## slice" remains only for a place with no disclosed shape). Nothing here names a place or a world.
class_name SliceProbeLayoutAudit
extends SliceProbe

const AUDIT_MODES := ["layout-audit"]
const FILE_ARG := "--layout-audit-file="


static func requested() -> bool:
	return requested_of(AUDIT_MODES) != ""


func _modes() -> Array:
	return AUDIT_MODES


func _run(mode: String) -> void:
	match mode:
		"layout-audit": _audit()
		_: await super(mode)


func _audit() -> void:
	print("== 3D-UP T-4 -- every recorded place, drawn by the layout both ways ==\n")
	var path := ""
	for a in OS.get_cmdline_user_args():
		if a.begins_with(FILE_ARG):
			path = a.trim_prefix(FILE_ARG)
	var parsed: Variant = JSON.parse_string(FileAccess.get_file_as_string(path)) if path != "" else null
	if typeof(parsed) != TYPE_ARRAY or (parsed as Array).is_empty():
		_exit_code = 1
		print("FAIL: %s is not a non-empty array of observations\n\n1 LAYOUT-AUDIT CHECKS FAILED" % path)
		return
	var world := SliceWorlds.current.key if SliceWorlds.current != null else ""
	var by_place := {}
	for frame in parsed:
		var o := MineWorldObservation.new(frame)
		if o.place() != "" and not by_place.has(o.place()):
			by_place[o.place()] = o
	var fails := 0
	var unshaped := 0
	for place in by_place:
		var obs: MineWorldObservation = by_place[place]
		var shaped := typeof(obs.component_value(place, "place-shape")) == TYPE_DICTIONARY
		var first := _drawn([obs], place)
		var entered := "none"
		var from := ""
		for p in obs.component(place, "passages").get("leads_to", []):
			var to := String(p.get("to", {}).get("entity", "")) if typeof(p) == TYPE_DICTIONARY else ""
			if not by_place.has(to):
				continue
			var got := _drawn([by_place[to], obs], place)
			if from == "" or (not _draws(entered) and _draws(got)):
				from = to
				entered = got
			if _draws(got):
				break
		var t: Variant = obs.entity(place).get("tags", [])
		print("AUDIT %s" % JSON.stringify({"world": world, "place": place, "tags": t, "first": first,
			"entered": entered, "from": from, "shape": shaped}))
		if not shaped:
			unshaped += 1
		elif not _draws(first) or not _draws(entered):
			fails += 1
			print("FAIL: place %s (tags %s) is not drawn %s (bound %s)" % [place, t,
				"as the seat's first place" if not _draws(first) else "entering from %s" % from,
				first if not _draws(first) else entered])
	print("\n%d places, %d without a disclosed shape" % [by_place.size(), unshaped])
	if fails > 0:
		_exit_code = 1
	print("all layout-audit checks pass" if fails == 0 else "%d LAYOUT-AUDIT CHECKS FAILED" % fails)


## How a fresh layout binds `place` after learning `observations` in order: its `drawn_as` (`door` included,
## which `_draws` does not count), or "none".
static func _drawn(observations: Array, place: String) -> String:
	var lay := SliceLayout.new()
	for o in observations:
		lay.learn(o)
	var kind := String(lay.drawn_as.get(place, "none"))
	# a binding with no frame on the scene draws nothing; `door` is reported as itself either way
	return kind if lay.is_drawn(place) or kind == SliceLayout.DOOR else "none"


## Whether a binding draws its place: a ROOM, the STREET or a SHELL. `door` (nothing drawn behind it) and
## `none` do not.
static func _draws(kind: String) -> bool:
	return kind in [SliceLayout.ROOM, SliceLayout.STREET, SliceLayout.SHELL]
