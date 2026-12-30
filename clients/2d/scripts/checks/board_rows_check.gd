extends SceneTree

## Every row of a long notice on the 2D board starts at the same place, further in than its heading, headless:
##
##   godot --headless --path clients/2d --script res://scripts/checks/board_rows_check.gd
##
## The 3D board has the same check in its `hud_panels_check.gd`.

const Board := preload("res://scripts/hud/board_panel.gd")
const NOTICE := "Fresh tulips today, until they are gone. Ask for Hana at the flower stall beside the fountain, and bring something to carry them home in."


func _init() -> void:
	_run.call_deferred()


func _run() -> void:
	var board := Board.new()
	root.add_child(board)
	board._box.visible = true
	board.rows = [{"title": "news.street", "lines": [NOTICE], "available": true, "buttons": []}]
	board._draw(MineWorldObservation.new({"observer": "9", "at": 100, "self_location": null, "entities": [],
		"relations": [], "events": [], "affordances": []}))
	for i in 3:
		await process_frame
	var starts := PackedFloat32Array()
	for line: Node in board._column.get_children():
		if line is Label and line.text == NOTICE:
			starts = MineWorldIndent.row_starts(line)
	var ok := starts.size() >= 2 and starts[0] >= 8.0 and starts.count(starts[0]) == starts.size()
	print("[PASS] " if ok else "[FAIL] ", "a long notice on the board: its rows start at %s" % starts)
	print("board_rows_check: %s" % ("PASS" if ok else "FAIL"))
	board.free()
	quit(0 if ok else 1)
