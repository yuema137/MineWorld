## A bundled world drawn headless from its recorded observations (`tests/fixtures/observations/layout/`), as the running
## client draws it: its depiction, its places, its furnishings. For the checks.
class_name RecordedWorld
extends RefCounted

const RECORDED := "res://../../tests/fixtures/observations/layout/%s.json"

var stage := Node3D.new()
var depiction: SliceDepiction
var drawn: Node3D
var layout := SliceLayout.new()
var seen: Array[MineWorldObservation] = []
var furnishings: SliceFurnishings


## Draws `world` under `parent`. `far_field`: whose far field to take where the pack has none for `world`.
static func draw(world: String, parent: Node, far_field := "") -> RecordedWorld:
	var w := RecordedWorld.new()
	parent.add_child(w.stage)
	SliceDoors.rows.clear()   # a client draws one world; these are the doors of the world drawn before
	w.depiction = SliceWorlds.open(world)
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
	var shells := SliceShells.load_pack(pack)
	w.furnishings = SliceFurnishings.load_pack(pack)
	for o in w.seen:
		shells.observe(o, w.layout, w.drawn)
		w.furnishings.observe(o, w.layout, w.drawn)
	return w
