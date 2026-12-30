## A bundled world drawn headless from its recorded observations (`tests/fixtures/observations/layout/`), as the running
## client draws it: its depiction, its places, its furnishings. For the checks.
class_name RecordedWorld
extends RefCounted

const RECORDED := "res://../../tests/fixtures/observations/layout/%s.json"
## The far field to draw a world with that the pack has none for (a world of the tests).
const PLAIN_FAR_FIELD := "bodies-yard"

var stage := Node3D.new()
var depiction: SliceDepiction
var drawn: Node3D
var layout := SliceLayout.new()
var seen: Array[MineWorldObservation] = []
var furnishings: SliceFurnishings
var shells: SliceShells
var shell_doors := SliceShellDoors.new()


## Every world whose places are recorded: the files of the folder, so a new recording is checked without a list to change.
static func all() -> PackedStringArray:
	var dir := ProjectSettings.globalize_path(RECORDED.get_base_dir()).simplify_path()
	var out := PackedStringArray()
	for file in DirAccess.get_files_at(dir):
		if file.get_extension() == "json":
			out.append(file.get_basename())
	assert(not out.is_empty(), "no recorded world in %s" % dir)
	return out


## Draws `world` under `parent`. `far_field`: whose far field to take where the pack has none for `world`. `file`: its
## depiction file, for a world of the tests that no pack draws.
static func draw(world: String, parent: Node, far_field := "", file := "") -> RecordedWorld:
	var w := RecordedWorld.new()
	parent.add_child(w.stage)
	SliceDoors.rows.clear()   # a client draws one world; these are the doors of the world drawn before
	if file == "":
		w.depiction = SliceWorlds.open(world)
	else:
		var data := SliceDataDepiction.new()
		data.key = world
		data.file_path = file
		w.depiction = data
	var pack: String = SlicePack.select().dir
	var far := MineWorldFarField.load_for(pack, w.depiction.far_field_key(), "3d")
	if not far.ok() and far_field != "":
		far = MineWorldFarField.load_for(pack, far_field, "3d")
	w.drawn = w.depiction.build(w.stage, far, true)
	w.layout.depiction = w.depiction
	for frame in JSON.parse_string(FileAccess.get_file_as_string(RECORDED % world)):
		w.seen.append(MineWorldObservation.new(frame))
	# A place is drawn once a neighbour's passage has told where it lies, so the list is gone through until
	# nothing new can come.
	for i in w.seen.size():
		for o in w.seen:
			w.layout.learn(o)
	w.shells = SliceShells.load_pack(pack)
	w.furnishings = SliceFurnishings.load_pack(pack)
	for o in w.seen:
		w.shells.observe(o, w.layout, w.drawn)
		w.furnishings.observe(o, w.layout, w.drawn)
	return w


## Opens the closed doors with a place behind them. Two physics frames after `draw`: the floor laid through a door takes the
## height of the ground before it.
func open_doors() -> void:
	shell_doors.observe(layout, shells, drawn)
