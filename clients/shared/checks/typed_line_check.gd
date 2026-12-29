extends SceneTree

## The typed line under real key events (#1021): both questions of a notice take typing, one Esc closes the line,
## and what was typed comes back. That typing walks nobody needs a whole client: the `keys` step of
## `tools/cli/tests/client_trade.rs`.
##
##   godot --headless --path clients/shared --script res://checks/typed_line_check.gd

var _fails := 0
var _sent: Array = []


func _init() -> void:
	_run()


func _run() -> void:
	await process_frame
	var line := MineWorldLineInput.new()
	root.add_child(line)
	await process_frame
	# As in the clients: what is hidden is the box around the button.
	var menu := PanelContainer.new()
	var entry := Button.new()
	menu.add_child(entry)
	root.add_child(menu)
	MineWorldLateFocus.give(entry)
	await process_frame
	_check(entry.has_focus(), "a control just built takes the keys")
	entry.release_focus()
	MineWorldLateFocus.give(entry)
	menu.visible = false
	await process_frame
	_check(not entry.has_focus(), "a menu that closed in the frame it was drawn in takes no keys")
	menu.visible = true
	MineWorldLateFocus.give(entry)
	menu.visible = false
	line.ask("chosen in the frame the menu was drawn in", PackedStringArray(), Callable())
	await _type("abc")
	_check(line.typed() == "abc", "a menu that closed takes no key from the line, which held '%s'" % line.typed())
	menu.visible = true
	MineWorldLateFocus.give(entry)
	await process_frame
	await _type("d")
	_check(line.typed() == "abcd", "a menu that opens takes no key from the line, which held '%s'" % line.typed())
	line.cancel()
	menu.free()
	var form := MineWorldNoticeForm.new(line, func(_offered: Dictionary, input: Dictionary) -> String:
		_sent.append(input)
		return "t%d" % _sent.size())
	var button := {"affordance": {}, "fill": {"topic": "news"}, "minutes": [60, 120]}
	form.write(button)
	await _type("abc")
	await _key(KEY_ENTER)
	await _type("60")
	_check(line.typed() == "60", "the second question takes typing at once, held '%s'" % line.typed())
	await _key(KEY_ENTER)
	_check(_sent == [{"topic": "news", "text": "abc", "minutes": "60"}], "sent %s" % str(_sent))
	line.cancel()
	form.answered("t1", {"accepted": {}})
	form.write(button)
	await _type("x")
	await _key(KEY_ESCAPE)
	_check(not line.is_open(), "one Esc closes the line")
	form.write(button)
	_check(line.typed() == "x", "a text left with Esc comes back, held '%s'" % line.typed())
	await _type("y")
	form.write(button)
	_check(line.typed() == "xy", "the button pressed while typing changes nothing, held '%s'" % line.typed())
	form.write({"affordance": {}, "fill": {"topic": "other"}, "minutes": [60, 120]})
	_check(line.typed() == "", "another topic's text starts empty, held '%s'" % line.typed())
	form.write(button)
	_check(line.typed() == "xy", "the first topic's text comes back, held '%s'" % line.typed())
	line.ask("someone else's question", PackedStringArray(), Callable())
	await _type("hello")
	line.cancel()
	form.write(button)
	_check(line.typed() == "xy", "another question's words are not taken for the notice, held '%s'" % line.typed())
	line.cancel()
	var other_form := MineWorldNoticeForm.new(line, form.send)
	_sent.clear()
	other_form.write(button)
	await _type("abc")
	await _key(KEY_ENTER)
	await _type("60")
	await _key(KEY_ENTER)
	other_form.write(button)
	other_form.answered("t1", {"accepted": {}})
	await _key(KEY_ESCAPE)
	other_form.write(button)
	_check(line.typed() == "", "a posted text is not offered again, held '%s'" % line.typed())
	await _type("old")
	other_form.reset()
	_check(not line.is_open(), "another world closes the question for the text")
	other_form.write(button)
	_check(line.typed() == "", "and forgets the text, held '%s'" % line.typed())
	await _type("abc")
	await _key(KEY_ENTER)
	other_form.reset()
	_check(not line.is_open(), "another world closes the question for the minutes")
	await _key(KEY_ENTER)
	_check(_sent.size() == 1, "and nothing more is sent, sent %s" % str(_sent))
	line.ask("someone else's question", PackedStringArray(), Callable())
	other_form.reset()
	_check(line.is_open(), "another's question stays open")
	line.cancel()
	for pair in [["60", 3600], ["-5", 0], ["ten", 0], ["", 0], ["71582788", 4294967280], ["71582789", 0], ["99999999999999999999", 0]]:
		_check(MineWorldNoticeForm.seconds(pair[0]) == pair[1], "%s minutes are %d s" % pair)
	print("typed_line_check: ", "PASS" if _fails == 0 else "FAIL")
	quit(1 if _fails else 0)


func _type(said: String) -> void:
	for letter in said:
		await _key(OS.find_keycode_from_string(letter.to_upper()), letter.unicode_at(0))


func _key(code: Key, unicode: int = 0) -> void:
	for down in [true, false]:
		var event := InputEventKey.new()
		event.keycode = code
		event.physical_keycode = code
		event.unicode = unicode if down else 0
		event.pressed = down
		Input.parse_input_event(event)
		Input.flush_buffered_events()
	await process_frame


func _check(ok: bool, what: String) -> void:
	if not ok:
		_fails += 1
		print("[FAIL] ", what)
