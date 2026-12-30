extends SceneTree

## A renderer that names a decoration its pack binds no sprite to (#719): the rest of the town is drawn, and drawn again
## when the layout changes, and what is missing is said once.
##
##   godot --headless --path clients/2d --script res://scripts/harness/missing_dressing_check.gd

const Presentation := preload("res://scripts/presentation.gd")
const Plan := preload("res://scripts/projection.gd")
const Town := preload("res://scripts/town.gd")
const Places := preload("res://scripts/scene/places.gd")
const PACK := "res://../../presentation/mineworld-default/2D"
const REBUILDS := 3
## Roles no pack binds: one decoration of a lawn and one before a façade.
const ON_THE_LAWN := "prop:no-such-tree"
const BY_THE_DOOR := "prop:no-such-pot"


## What the engine is told to print.
class Heard:
	extends Logger
	var lines := PackedStringArray()

	func _log_error(_function: String, _file: String, _line: int, code: String, rationale: String, _notify: bool,
			_type: int, _traces: Array[ScriptBacktrace]) -> void:
		lines.append(code + " " + rationale)


var _fails := 0


func _init() -> void:
	_run()


func _run() -> void:
	await process_frame
	var whole := await _drawn(false)
	var heard := Heard.new()
	OS.add_logger(heard)
	var left := await _drawn(true)
	OS.remove_logger(heard)
	_check(whole[0] > 2, "the whole town is drawn: %s pieces" % [whole])
	for n in REBUILDS:
		_check(whole[n] == whole[0], "drawing %d of the whole town has as many pieces: %s" % [n + 1, whole])
		_check(left[n] == whole[0] - 2, "drawing %d leaves out the two and nothing else: %s of %s" % [n + 1, left, whole])
	for role: String in [ON_THE_LAWN, BY_THE_DOOR]:
		var said := Array(heard.lines).filter(func(line: String) -> bool: return line.contains(role)).size()
		_check(said == 1, "%s is said to be missing once, not %d times" % [role, said])
	print("missing_dressing_check: ", "PASS" if _fails == 0 else "FAIL")
	quit(1 if _fails else 0)


## How many pieces stand in the town after each drawing of it.
func _drawn(two_missing: bool) -> Array[int]:
	var presentation := Presentation.new()
	presentation.load_pack(ProjectSettings.globalize_path(PACK), "")
	if two_missing:
		presentation.renderer["outdoor"]["square"]["dressing"][0]["role"] = ON_THE_LAWN
		presentation.renderer["facades"]["cafe"]["dressing"][0]["role"] = BY_THE_DOOR
	var town := Town.new()
	town.origins = {"road": Vector2i.ZERO}
	town.passages = {"road": [
		{"to": "lawn", "here": Vector2i(0, 0), "there": Vector2i.ZERO, "to_tags": PackedStringArray(["square"])},
		{"to": "front", "here": Vector2i(15000, 0), "there": Vector2i.ZERO, "to_tags": PackedStringArray(["cafe"])}]}
	town.tags = {"lawn": PackedStringArray(["square"]), "front": PackedStringArray(["cafe"])}
	var parent := Node2D.new()
	var world := Node2D.new()
	root.add_child(parent)
	parent.add_child(world)
	var places := Places.new()
	parent.add_child(places)
	places.setup(Plan.new(Plan.PLAN, 24.0), presentation, town, world, parent)
	var pieces: Array[int] = []
	for n in REBUILDS:
		town.version += 1
		places.reconcile(MineWorldObservation.new({}))
		await process_frame
		await process_frame
		pieces.append(world.get_child_count())
	parent.queue_free()
	await process_frame
	return pieces


func _check(ok: bool, what: String) -> void:
	if not ok:
		_fails += 1
		print("[FAIL] ", what)
