extends SceneTree

## A player's close always closes (#609, #657 review), headless, two modes:
##
##   --mode=overlay-fails  the "Closing…" overlay errors; the close must still quit (exit 0).
##   --mode=second-close   a closing that outlasted its cap; a second close must quit at once (exit 0).
##
## Each mode prints what it set up, then closes. A window that cannot close never exits, so the test
## (`tools/cli/tests/client_3d_close.rs`) runs this under a time limit and judges the exit and the lines.
##
##   godot --headless --path clients/3d-spike --script res://scripts/slice/close_check.gd -- --mode=overlay-fails


func _initialize() -> void:
	var mode := ""
	for argument in OS.get_cmdline_user_args():
		if argument.begins_with("--mode="):
			mode = argument.trim_prefix("--mode=")
	var clock := SliceClock.new()
	root.add_child(clock)
	await process_frame  # the clock is in the tree from the first frame on
	match mode:
		"overlay-fails":
			clock.closing_overlay = func() -> void:
				print("close_check: the overlay runs and fails")
				var missing: Node = null
				missing.add_child(Node.new())
			print("close_check: closing with a failing overlay")
			clock.close_game()
		"second-close":
			# A first close still under way (its drain stuck) for longer than the closing cap.
			clock._quitting = true
			clock._quit_began_ms = Time.get_ticks_msec() - SliceQuit.CLOSE_LIMIT_MS - 1
			print("close_check: a second close after the cap")
			clock.close_game()
		_:
			printerr("close_check: unknown mode %s" % mode)
			await SliceQuit.when_drained(self, 2)
