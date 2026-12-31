extends SceneTree

## The texts of a drawn sign stand apart (platform sign, Lakeside), headless:
##
##   godot --headless --path clients/3d-spike --script res://scripts/checks/sign_lines_check.gd
##
## Each world of WORLDS is drawn from its depiction, in each language of LANGUAGES. Its boards show each of STATES: no
## service, and departures of one and of five lines.
##
## 1. No two texts on one face overlap: every pair of `Label3D` that face the same way, at most FACE_M apart in depth.
## 2. The heading and the body of every departures board stay on the board.
## 3. A walker in front of a Lakeside shell can see its doorway name past the wall, lintel and roof.
##
## Prints `[FAIL] …` lines and `sign_lines_check: PASS|FAIL`; exits non-zero on a failure.

const WORLDS := ["lakeside", "social-cafe", "market-town"]
const LANGUAGES := ["en", "zh_Hans"]
const FACE_M := 0.05
## Two texts may touch by this much, in metres.
const TOUCH_M := 0.002
## A line's box is taller than its letters: this share of the letter size above them is always empty.
const EMPTY_ABOVE := 0.18

var _fails := 0
var _boards := 0
var _pairs := 0


func _init() -> void:
	# Deferred: during _init the root is not yet in the tree.
	_run.call_deferred()


func _run() -> void:
	MineWorldText.load_layers(SlicePack.select().dir)
	MineWorldText.install_font_fallback()
	for world: String in WORLDS:
		await _check_world(world)
	_check(_boards >= 3 and _pairs > 0, "%d boards and %d pairs of texts were looked at" % [_boards, _pairs], "too few")
	print("sign_lines_check: %s" % ("PASS" if _fails == 0 else "FAIL"))
	await SliceQuit.when_drained(self, 0 if _fails == 0 else 1)


func _check_world(world: String) -> void:
	var stage := Node3D.new()
	root.add_child(stage)
	SliceDoors.rows.clear()
	var depiction := SliceWorlds.open(world) as SliceDataDepiction
	var far := MineWorldFarField.load_for(SlicePack.select().dir, depiction.far_field_key(), "3d")
	var drawn := depiction.build(stage, far, true)
	var boards := drawn.find_children("*", "Node3D", true, false).filter(func(n: Node) -> bool:
		return n.get_meta("mw_fixture", "") == "board")
	for language: String in LANGUAGES:
		MineWorldText.set_language(language)
		for lines: int in [0, 1, 5]:
			for board: Node3D in boards:
				StationPieces.show(board, {"board": _departures(lines)})
			for i in 3:
				await process_frame
			_check_apart("%s, %s, %d departures" % [world, language, lines], drawn)
			for board: Node3D in boards:
				_boards += 1
				_check_on_board("%s, %s, %d departures" % [world, language, lines], board)
	MineWorldText.set_language("en")
	if world == "lakeside":
		_check_door_names(drawn)
	stage.queue_free()
	for i in 3:
		await process_frame


## Look from the street, not from the label: a reversed or misplaced sign must not move its observer.
func _check_door_names(drawn: Node3D) -> void:
	var owners := {"Boathouse": "boathouse", "Bakery": "bakery", "Halt": "halt", "Tickets": "halt-tickets"}
	var seen := []
	for sign: Label3D in drawn.find_children("*", "Label3D", true, false):
		if not owners.has(sign.text):
			continue
		seen.append(sign.text)
		var shell := drawn.get_node("Shells/" + owners[sign.text]) as Node3D
		var rows := SliceDoors.rows.filter(func(r: Array) -> bool: return r[2] == sign.text)
		if rows.is_empty():
			_check(false, "%s has a registered door" % sign.text, "none")
			continue
		var row: Array = rows[0]
		var out := Vector3(sin(row[1]), 0.0, cos(row[1]))
		var eye: Vector3 = row[0] + out * 5.0 + Vector3.UP * (row[5] + 1.6)
		var box := sign.get_aabb()
		var clear := box.size.x > 0.0 and box.size.y > 0.0 and sign.global_basis.z.dot(out) > 0.0
		for x in [0.1, 0.5, 0.9]:
			for y in [0.2, 0.5, 0.8]:
				var target := sign.to_global(box.position + Vector3(x * box.size.x, y * box.size.y, 0))
				clear = clear and not _occluded(shell, eye, target)
		_check(clear, "%s: the name is visible across its face" % sign.text, "obscured or facing away")
	seen.sort()
	var expected := owners.keys()
	expected.sort()
	_check(seen == expected, "each shell doorway has exactly one name", str(seen))


static func _occluded(shell: Node3D, eye: Vector3, target: Vector3) -> bool:
	for part: MeshInstance3D in shell.find_children("*", "MeshInstance3D", true, false):
		var a := part.to_local(eye)
		var b := part.to_local(target)
		if not part.get_aabb().intersects_segment(a, b):
			continue
		var faces := part.mesh.get_faces()
		for i in range(0, faces.size(), 3):
			if Geometry3D.segment_intersects_triangle(a, b, faces[i], faces[i + 1], faces[i + 2]) != null:
				return true
	return false


static func _departures(lines: int) -> Dictionary:
	var rows := []
	for i in lines:
		rows.append({"line": "Lakeside local %d" % (i + 1), "next": [28_800 + 600 * i, 32_400 + 600 * i]})
	return {"state": MineWorldStationState.LINES if lines > 0 else MineWorldStationState.NONE, "lines": rows}


func _check_apart(label: String, drawn: Node3D) -> void:
	var texts := drawn.find_children("*", "Label3D", true, false).filter(func(n: Node) -> bool:
		return (n as Label3D).is_visible_in_tree() and (n as Label3D).text != "")
	var overlaps := []
	for i in texts.size():
		var a := texts[i] as Label3D
		var face := a.global_transform.affine_inverse()
		for j in range(i + 1, texts.size()):
			var b := texts[j] as Label3D
			var seen := face * b.global_transform
			if seen.basis.z.normalized().z < 0.99 or absf(seen.origin.z) > FACE_M or seen.origin.length() > 6.0:
				continue
			_pairs += 1
			var common := _letters(a, Transform3D.IDENTITY).intersection(_letters(b, seen))
			if common.size.x > TOUCH_M and common.size.y > TOUCH_M:
				overlaps.append("'%s' and '%s' share %.2f x %.2f m" % [a.text, b.text, common.size.x, common.size.y])
	_check(overlaps.is_empty(), "%s: no two texts of a sign overlap" % label, "; ".join(PackedStringArray(overlaps)))


func _check_on_board(label: String, board: Node3D) -> void:
	var size: Vector2 = board.get_meta("mw_face_m", Vector2.ZERO)
	var face := Rect2(-size * 0.5, size).grow(TOUCH_M)
	for name: String in ["Heading", "Body"]:
		var text := board.get_node(name) as Label3D
		var rect := _rect(text.transform * text.get_aabb())
		_check(rect.has_area() and face.encloses(rect), "%s: '%s' stays on its board of %.1f x %.1f m" % [label,
			text.text.get_slice("\n", 0), size.x, size.y], "it takes %s" % rect)


## The part of `text`'s box that holds letters, seen from `from`.
static func _letters(text: Label3D, from: Transform3D) -> Rect2:
	var rect := _rect(from * text.get_aabb())
	rect.size.y -= EMPTY_ABOVE * text.font_size * text.pixel_size
	return rect


static func _rect(box: AABB) -> Rect2:
	return Rect2(box.position.x, box.position.y, box.size.x, box.size.y)


func _check(ok: bool, what: String, else_what: String) -> void:
	if ok:
		print("  ok: %s" % what)
	else:
		_fails += 1
		print("[FAIL] %s: %s" % [what, else_what])
