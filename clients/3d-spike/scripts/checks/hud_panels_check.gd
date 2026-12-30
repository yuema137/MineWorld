extends SceneTree

## The panels over the game view can be read, and cover no status line (#1074), headless and deterministic:
##
##   godot --headless --path clients/3d-spike --script res://scripts/checks/hud_panels_check.gd
##
## The real panels (`SliceBoardPanel`, `SliceOfferMenu`, `SliceTradePanel`, `SliceInspectPanel`) over the real
## status lines (`ControlsHud`), filled with made-up rows, in a 1600 x 900 view:
##
## 1. Contrast. Every text in a panel, in every state a button has, reaches 4.5:1 against what it stands on:
##    WCAG 2.2 success criterion 1.4.3 (https://www.w3.org/TR/WCAG22/#contrast-minimum), with its definitions of
##    contrast ratio and relative luminance. The colours are taken from the drawn nodes: the view, then the
##    panel's box, then the button's own box, then the text, blended in sRGB as Godot's 2D renderer does. The view
##    is the worst of white (a sunlit wall, the brightest a pixel can be), a bright sky and black. The text's
##    shadow, which only helps, is left out. The criterion exempts disabled buttons; ours say why an act cannot
##    be done, so they are held to it too.
## 2. Places. No visible panel covers a status line or its bar, leaves the view, or covers a panel that is open
##    with it: for short, wide and many status lines, for a line that grows, and for short and long panels. The
##    panels are arranged as the slice arranges them (`SliceMain.arrange`), and once placed they stay put.
##
## 3. The message at the bottom centre (#1082): with menus and shop open, with the typed line open, with both at
##    once and with people speaking, all of it can be read. It is the message that gives way, and it stands at its old place when nothing is there.
##
## Prints `[FAIL] …` lines and `hud_panels_check: PASS|FAIL`; exits non-zero on a failure.

const VIEW := Vector2i(1600, 900)
const LEAST_CONTRAST := 4.5
const VIEWS := {"white": Color(1, 1, 1), "bright sky": Color(0.53, 0.81, 0.98), "black": Color(0, 0, 0)}
const ME := "9"
const GRACE := "16"
const NEED := "a need: in its words — 1849 / 2000 kcal (2100 kcal a day)"
const LINES := {
	"short": ["place: Brightwork Studio", "world: seated as Hana Sato", "looking at: -", "", "Thu 8 Oct 2026, 7:00 AM",
		"E  talk   ·   Tab  their menu   ·   B  you", "Money: $25,000.00  ·  worth $25,000.00 (2 not valued)",
		"New notices: 1  ·  N  read"],
	"wide": ["place: Brightwork Studio", "world: seated as Hana Sato",
		"looking at: Grace Liu  —  talk [E]  ·  shove [R] (not now)  ·  propose an activity (not now)  ·  give (not now)  ·  "
			+ "sell her something (not now)  ·  ask her to come along (not now)",
		"a woman in her forties with short dark hair and round glasses, a green apron over a grey shirt, flour on both "
			+ "sleeves, looking tense and in a hurry",
		"Thu 8 Oct 2026, 7:00 AM", "Money: $25,000.00"],
}

## Wider than a line may be: a name of 60 letters in an act.
const LONG := "Offer Bartholomew Featherstonehaugh-Cholmondeley of Lower Slaughter a cup of coffee (not now: too far away)  ·  needs 1.5 m"
const NOTICE := "Fresh tulips today, until they are gone. Ask for Hana at the flower stall beside the fountain, and bring something to carry them home in."

var _fails := 0
var _hud: ControlsHud


class FakeLink:
	extends SliceLink

	func shown_text(id: String) -> String:
		return "You" if id == ME else "Grace Liu"


func _init() -> void:
	# Deferred: during _init the root is not yet in the tree, so a node added to it would not get its _ready.
	_run.call_deferred()


func _run() -> void:
	root.size = VIEW
	root.content_scale_size = VIEW
	for lines: String in LINES:
		for needs in [0, 7]:
			_hud = ControlsHud.new()
			root.add_child(_hud)
			_status(LINES[lines], needs)
			_hud._toast = SliceHudMessage.new()
			_hud.add_child(_hud._toast)
			await _each_panel("%s status lines, %d needs" % [lines, needs])
			_hud.free()
	await _scrolling()
	_same_look()
	print("hud_panels_check: %s" % ("PASS" if _fails == 0 else "FAIL"))
	await SliceQuit.when_drained(self, 0 if _fails == 0 else 1)


## The status lines as `ControlsHud` stacks them, with the first two it makes itself and a bar for each need.
func _status(lines: Array, needs: int) -> void:
	_hud._line("W A S D  move     Shift  jog     Space  jump     V  camera     Esc  menu", Vector2(18, 14), 15)
	for text: String in ["camera: first person"] + lines:
		_hud.add_line(text)
	var rows := SliceNeedsHud.new()
	_hud.add_child(rows)
	rows._hud = _hud
	for i in needs:
		var line := _hud.add_line(NEED)
		rows._show_bar(i, 600, 1000, line)


func _each_panel(where: String) -> void:
	var link := FakeLink.new()
	link.client = MineWorldClient.new()
	link.client.latest = _seen()
	link.client.observer = ME
	link.things = SliceThings.new(link)
	var trade := MineWorldTrade.new({}, func(id: String) -> String: return id, func(code: Variant) -> String: return str(code))
	for rows in [3, 80]:
		var board := SliceBoardPanel.new()
		board.link = link
		board.trade = trade
		root.add_child(board)
		board._box.visible = true
		board.publishing = [{"title": "news.street  ·  you may publish here", "lines": ["You have not posted here yet"],
			"available": false, "buttons": [{"label": "Post a notice"}]}]
		board.rows = _notices(rows)
		board.rows.append({"title": "news.street", "lines": [NOTICE], "available": true, "buttons": []})
		board._draw(link.client.latest)
		await _judge("%s: the board with %d notices" % [where, rows], [board._box])
		_set_in("a long notice on the board", board._column, NOTICE)
		var looking: Label = _hud.get_child(4)
		var before := looking.text
		looking.text = LINES["wide"][2]
		await _judge("%s: the board with %d notices, when a line grows" % [where, rows], [board._box])
		looking.text = before
		board.free()
	for rows in [3, 20]:
		var inspect := SliceInspectPanel.new()
		root.add_child(inspect)
		var said := PackedStringArray()
		for i in rows:
			said.append("line %d: a woman in her forties with short dark hair and round glasses" % i)
		inspect.present("Grace Liu", said)
		await _judge("%s: the inspect panel with %d lines" % [where, rows], [inspect._box])
		inspect.free()
	for about in [ME, GRACE]:
		for rows in [3, 14]:
			var menu := SliceOfferMenu.new()
			menu.link = link
			menu.things = link.things
			root.add_child(menu)
			var shop := SliceTradePanel.new()
			shop.link = link
			shop.menu = menu
			shop.trade = trade
			root.add_child(shop)
			SliceHudPanel.give_way(menu.boxes() + shop.boxes())
			_fill(menu, shop, about, rows)
			await _judge("%s: the menu of %s with %d entries, and the shop panel" % [where, link.shown_text(about), rows],
				[menu._box, menu._have, shop._box])
			if about == ME:
				shop._waiting = {"row": shop.rows[0], "button": 0, "values": {"amount": "x"}, "need": "amount", "error": true}
				shop._draw(link.client.latest)
				await _judge("%s: the price field" % where, [menu._box, menu._have, shop._box])
			shop.free()
			menu.free()
	await _together(where, link, trade)
	await _each_frame(where, link, trade)
	await _message(where, link, trade)
	link.client.free()
	link.free()


## More entries than the view is high, and longer than a line may be (#1088): the panels keep their places, every
## entry can be scrolled into sight, the arrow keys and the wheel scroll, and a new answer of the world leaves the
## player where they were in the list.
func _scrolling() -> void:
	_hud = ControlsHud.new()
	root.add_child(_hud)
	_status(LINES["wide"], 7)
	var link := FakeLink.new()
	link.client = MineWorldClient.new()
	link.client.latest = _seen()
	link.client.observer = ME
	link.things = SliceThings.new(link)
	var trade := MineWorldTrade.new({}, func(id: String) -> String: return id, func(code: Variant) -> String: return str(code))
	for about: String in [ME, GRACE]:
		var menu := SliceOfferMenu.new()
		menu.link = link
		menu.things = link.things
		var shop := SliceTradePanel.new()
		shop.link = link
		shop.menu = menu
		shop.trade = trade
		var board := SliceBoardPanel.new()
		board.link = link
		board.trade = trade
		var inspect := SliceInspectPanel.new()
		for panel: Node in [menu, shop, board, inspect]:
			root.add_child(panel)
		SliceMain.arrange(menu, shop, board, inspect)
		_fill(menu, shop, about, 40)
		for i in [1, 39]:
			menu.entries[i]["label"] = "%d. %s" % [i, LONG]
		menu.panels[0]["rows"].append(LONG)
		for i in 60:
			menu.panels[0]["rows"].append("Tulips × %d" % i)
		menu._keys.opened()
		menu._draw()
		menu._draw_panels()
		shop.close()
		var what := "a long menu of %s" % link.shown_text(about)
		var boxes := [menu._box, menu._have, inspect._box]
		await _judge(what, boxes)
		await _reached(what, menu._scroll)
		if about == ME:
			await _reached("what you have, a long list", menu._have_scroll)
			_set_in("a long name you carry", menu._have_list, LONG)
		await _keeps_place(what, menu)
		var said := PackedStringArray()
		for i in 60:
			said.append(LONG)
		menu.close()
		inspect.present("Grace Liu", said)
		await _judge("a long inspect panel", boxes)
		await _reached("a long inspect panel", inspect._scroll)
		await _wheels("a long inspect panel", inspect)
		await _still(what, boxes)
		await _opens_on_a_late_entry(what, menu)
		await _long_shop(about, menu, shop, boxes)
		for panel: Node in [inspect, board, shop, menu]:
			panel.free()
	link.client.free()
	link.free()
	_hud.free()


## The first entry that can be chosen is the 25th of 40: the menu opens with it in sight, because Enter does it.
func _opens_on_a_late_entry(what: String, menu: SliceOfferMenu) -> void:
	menu.subject = menu.link.client.observer
	menu.entries = []
	for i in 40:
		menu.entries.append({"index": i, "label": "Give something, %d" % i, "enabled": i >= 24, "available": true,
			"action_type": "act-%d" % i, "target": null, "about": "", "kind": "complete", "affordance": {}})
	menu._box.visible = true
	menu._keys.opened()
	menu._scroll.scroll_vertical = 0
	menu._draw()
	for i in 6:
		await process_frame
	var focused := root.gui_get_focus_owner()
	if focused == null or focused.get_parent() != menu._list or focused.get_index() != 24 \
			or not menu._scroll.get_global_rect().grow(1.0).encloses(focused.get_global_rect()):
		_fail("%s: it opens with %s chosen, out of sight; the list stands at %d"
			% [what, focused, menu._scroll.scroll_vertical])
	else:
		print("[PASS] %s: it opens with its 25th entry chosen and in sight" % what)


## A shop with 40 kinds of goods beside a short menu: every row can be reached, also when it is drawn anew.
func _long_shop(about: String, menu: SliceOfferMenu, shop: SliceTradePanel, boxes: Array) -> void:
	var what := "a shop with 40 rows, menu of %s" % menu.link.shown_text(about)
	_fill(menu, shop, about, 4)
	for i in 36:
		shop.rows.append(shop.rows[i % 4].duplicate())
	shop.rows[39]["text"] = LONG
	shop._draw(menu.link.client.latest)
	await _judge(what, boxes + [shop._box])
	await _reached(what, shop._scroll)
	shop._scroll.scroll_vertical = 200
	await process_frame
	shop._draw(menu.link.client.latest)
	for i in 4:
		await process_frame
	if shop._scroll.scroll_vertical != 200:
		_fail("%s: drawn anew, the list moves from 200 to %d" % [what, shop._scroll.scroll_vertical])


func _reached(what: String, scroll: MineWorldFittedScroll) -> void:
	var sight: Dictionary = await scroll.scrolled_into_sight()
	if scroll.cut_off() <= 0.0 or sight["reached"] != sight["lines"]:
		_fail("%s: %s can be scrolled into sight, %d pixels do not fit" % [what, sight, scroll.cut_off()])
	else:
		print("[PASS] %s: all %d lines can be reached" % [what, sight["lines"]])


## Every row of the wrapped line `text` starts at the same place, further in than the heading.
func _set_in(what: String, list: Container, text: String) -> void:
	for line: Node in list.get_children():
		if line is Label and line.text == text and not line.is_queued_for_deletion():
			var starts := MineWorldIndent.row_starts(line)
			if starts.size() < 2 or starts[0] < 8.0 or starts.count(starts[0]) != starts.size():
				_fail("%s: its rows start at %s" % [what, starts])
			else:
				print("[PASS] %s: its %d rows start at %.0f" % [what, starts.size(), starts[0]])
			return
	_fail("%s is not drawn" % what)


## While a player looks around the mouse has no place on the screen: the wheel scrolls the inspect panel all the same.
func _wheels(what: String, inspect: SliceInspectPanel) -> void:
	inspect.mouse_looks = func() -> bool: return true
	var at := []
	for button: MouseButton in [MOUSE_BUTTON_WHEEL_DOWN, MOUSE_BUTTON_WHEEL_DOWN, MOUSE_BUTTON_WHEEL_UP]:
		var event := InputEventMouseButton.new()
		event.button_index = button
		event.pressed = true
		Input.parse_input_event(event)
		await process_frame
		at.append(inspect._scroll.scroll_vertical)
	var notch := SliceInspectPanel.WHEEL_PX
	if at != [notch, 2 * notch, notch]:
		_fail("%s: two notches of the wheel down and one up scroll to %s" % [what, at])
	else:
		print("[PASS] %s: the wheel scrolls it" % what)


func _keeps_place(what: String, menu: SliceOfferMenu) -> void:
	var fails := _fails
	for i in 30:
		await _key(KEY_DOWN)
	var focused := root.gui_get_focus_owner()
	if focused == null or focused.get_parent() != menu._list or focused.get_index() < 25 \
			or not menu._scroll.get_global_rect().grow(1.0).encloses(focused.get_global_rect()):
		_fail("%s: after 30 presses of the arrow key the focus is on %s, out of sight" % [what, focused])
		return
	var index := focused.get_index()
	# Where the arrow keys led, and with the wheel turned back to the top, where the focus is out of sight.
	for wheeled in [0, -2000]:
		menu._scroll.scroll_vertical += wheeled
		await process_frame
		var before := menu._scroll.scroll_vertical
		menu.entries[0]["label"] += "."
		menu._draw()
		for i in 4:
			await process_frame
		focused = root.gui_get_focus_owner()
		if focused == null or focused.get_index() != index or menu._scroll.scroll_vertical != before:
			_fail("%s: a new answer moves the focus from %d to %s and the list from %d to %d" % [what, index,
				focused, before, menu._scroll.scroll_vertical])
	if fails == _fails:
		print("[PASS] %s: the arrow keys scroll, and a new answer leaves the list where it was" % what)


func _key(code: Key) -> void:
	for pressed in [true, false]:
		var event := InputEventKey.new()
		event.keycode = code
		event.physical_keycode = code
		event.pressed = pressed
		Input.parse_input_event(event)
		await process_frame


## Panels open at the same time: N, B or Tab, and the inspect key do not shut each other out.
func _together(where: String, link: SliceLink, trade: MineWorldTrade) -> void:
	for about: String in ["", ME, GRACE]:
		for notices in [2, 6, 80]:
			var menu := SliceOfferMenu.new()
			menu.link = link
			menu.things = link.things
			var shop := SliceTradePanel.new()
			shop.link = link
			shop.menu = menu
			shop.trade = trade
			var board := SliceBoardPanel.new()
			board.link = link
			board.trade = trade
			var inspect := SliceInspectPanel.new()
			for panel: Node in [menu, shop, board, inspect]:
				root.add_child(panel)
			SliceMain.arrange(menu, shop, board, inspect)
			var boxes := [menu._box, menu._have, shop._box, board._box, inspect._box]
			for box: SliceHudPanel in boxes:
				if box.clear_of.any(func(other: SliceHudPanel) -> bool: return other == box or other.clear_of.has(box)):
					_fail("%s: two panels make way for each other" % where)
			board._box.visible = true
			board.rows = _notices(notices)
			board._draw(link.client.latest)
			var what := "%s: the board with %d notices" % [where, notices]
			if about != "":
				_fill(menu, shop, about, 11)
				what += " and the menu of %s" % link.shown_text(about)
				await _judge(what, boxes, false)
			inspect.present("Grace Liu", PackedStringArray(["in her forties", "short dark hair", "round glasses", "she/her"]))
			await _judge(what + " and the inspect panel", boxes, false)
			await _still(what, boxes)
			for panel: Node in [inspect, board, shop, menu]:
				panel.free()


## An answer comes while the menu it answers is open, and the typed line may be asking for the next one.
func _message(where: String, link: SliceLink, trade: MineWorldTrade) -> void:
	var menu := SliceOfferMenu.new()
	menu.link = link
	menu.things = link.things
	var shop := SliceTradePanel.new()
	shop.link = link
	shop.menu = menu
	shop.trade = trade
	var board := SliceBoardPanel.new()
	board.link = link
	board.trade = trade
	var talk := SliceTalkLine.new(link, SliceHudPanel.THEME)
	var message: Label = _hud.find_children("*", "SliceHudMessage", false, false)[0]
	for part: Node in [menu, shop, board, talk]:
		root.add_child(part)
	SliceHudPanel.give_way(menu.boxes() + shop.boxes() + board.boxes())
	var quiet := func() -> void:
		_hud._captions.clear()
		_hud._show_captions()
	# The first caption makes the label.
	_hud.caption(LINES["wide"][3])
	quiet.call()
	var over := [menu._box, menu._have, shop._box, board._box, talk.line._box, _hud._caption]
	for said: String in ["You bought Bread", "Not bought: they are too far away from you now",
			"Not posted: the notice is longer than this world allows, and you have posted three today"]:
		for open: String in ["", "the menu of Grace, 8 entries", "my menu, 8 entries", "my menu, 14 entries", "a long board",
				"three speech captions"]:
			for typing in [false, true]:
				_hud.toast(said)
				if said == "You bought Bread":
					# It is being read already when the panel opens over it.
					for i in 5:
						await process_frame
				if open.contains("menu"):
					_fill(menu, shop, GRACE if open.contains("Grace") else ME, 14 if open.contains("14") else 8)
				if open.contains("captions"):
					for i in 3:
						_hud.caption(LINES["wide"][3], 60.0)
				board._box.visible = open.contains("board")
				board.rows = _notices(80)
				board._draw(link.client.latest)
				if typing:
					talk.line.ask("Your notice on news.street:", PackedStringArray(["60", "120"]), Callable())
				var what := "%s: '%s' with %s%s" % [where, said.left(20), open if open != "" else "no panel",
					" and the typed line" if typing else ""]
				for i in 6:
					await process_frame
				_message_reads(what, message, over)
				if open == "" and typing:
					# Read on where it stands: the line closes, and only something in that very place moves it.
					var stood := message.position
					talk.line.cancel()
					for i in 3:
						await process_frame
					if message.position != stood:
						_fail("%s: it jumps when the line closes: %s, then %s" % [what, stood, message.position])
				if open == "" and not typing and absf(message.get_global_rect().end.y - (VIEW.y - 120.0)) > 1.0:
					_fail("%s: it left its place: %s" % [what, message.get_global_rect()])
				talk.line.cancel()
				menu.close()
				shop.close()
				board._box.visible = false
				quiet.call()
	for part: Node in [talk, board, shop, menu]:
		part.free()


## All of `message` is in the view, shown, and under nothing of `over` that is open.
func _message_reads(what: String, message: Label, over: Array) -> void:
	var at := message.get_global_rect()
	var bad := "" if message.modulate.a > 0.9 and at.has_area() else "is not shown"
	if not Rect2(Vector2.ZERO, Vector2(VIEW)).encloses(at):
		bad = "leaves the view"
	for box: Control in over:
		if box.is_visible_in_tree() and box.get_global_rect().intersects(at):
			bad = "is covered by a box at %s" % box.get_global_rect()
	if bad != "":
		_fail("%s: the message at %s %s" % [what, at, bad])
	else:
		print("[PASS] %s: the message at %s" % [what, at])


## Every frame drawn is right, also the first after a change: with the inspect panel open, which the slice makes
## before the others, the board opens, grows, shrinks, is pushed and closes, and the panel's own lines change (#1084, N1).
func _each_frame(where: String, link: SliceLink, trade: MineWorldTrade) -> void:
	var inspect := SliceInspectPanel.new()
	var menu := SliceOfferMenu.new()
	menu.link = link
	menu.things = link.things
	var shop := SliceTradePanel.new()
	shop.link = link
	shop.menu = menu
	shop.trade = trade
	var board := SliceBoardPanel.new()
	board.link = link
	board.trade = trade
	for panel: Node in [inspect, menu, shop, board]:
		root.add_child(panel)
	SliceMain.arrange(menu, shop, board, inspect)
	var boxes := [menu._box, menu._have, shop._box, board._box, inspect._box]
	var show_board := func(notices: int) -> void:
		board._box.visible = notices > 0
		board.rows = _notices(notices)
		board._draw(link.client.latest)
	var looking: Label = _hud.get_child(4)
	inspect.present("Grace Liu", PackedStringArray(["in her forties", "short dark hair", "round glasses"]))
	await _judge("%s: the inspect panel alone" % where, boxes, false)
	for change: Array in [["the board opens", show_board.bind(2)], ["the board grows", show_board.bind(80)],
			["the board shrinks", show_board.bind(2)],
			["a line grows and pushes the board", looking.set_text.bind(LINES["wide"][2])],
			["the line shrinks", looking.set_text.bind(looking.text)],
			["the board closes", show_board.bind(0)],
			["other lines", inspect.present.bind("Hana Sato", PackedStringArray(["tall", "in her thirties", "a long grey coat and a scarf"]))]]:
		(change[1] as Callable).call()
		await process_frame
		var what := "%s, the inspect panel open: %s" % [where, change[0]]
		await _still(what + ", first frame", boxes)
		await _judge(what, boxes, false)
	for panel: Node in [board, shop, menu, inspect]:
		panel.free()


## Nothing moves once it has its place.
func _still(what: String, boxes: Array) -> void:
	var rects := func() -> Array: return boxes.map(func(box: SliceHudPanel) -> Rect2: return box.get_global_rect())
	var before: Array = rects.call()
	for i in 8:
		await process_frame
		if rects.call() != before:
			_fail("%s: the panels go on moving: %s, then %s" % [what, before, rects.call()])
			return


func _fill(menu: SliceOfferMenu, shop: SliceTradePanel, about: String, rows: int) -> void:
	menu.subject = about
	menu._self = about == ME
	menu.entries = []
	for i in rows:
		menu.entries.append({"index": i, "label": "Give something %d (not now: too far away)  ·  needs 1.5 m" % i,
			"enabled": i % 3 != 2, "available": i % 3 == 0, "action_type": "act-%d" % i, "target": null, "about": "",
			"kind": "complete", "affordance": {}})
	menu.panels = [{"title": "What you have", "rows": ["Bread × 3", "Coffee × 1 (2 of 4 portions left)", "Tulips × 12"]}]
	menu._box.visible = true
	menu._have.visible = menu._self
	menu._draw()
	menu._draw_panels()
	shop.subject = about
	shop._self = menu._self
	shop.rows = []
	for i in 4:
		shop.rows.append({"text": "Bread  ·  $2.80", "available": i % 2 == 0, "item": "41", "amount": 280,
			"buttons": [{"label": "Buy"}, {"label": "Offer another price"}]})
	shop._draw(menu.link.client.latest)


## Lets the layout settle, then holds the open panels among `boxes` to both rules, or, without `contrast`, to the places.
func _judge(what: String, boxes: Array, contrast := true) -> void:
	for i in 6:
		await process_frame
	var fails := _fails
	var open := boxes.filter(func(box: SliceHudPanel) -> bool: return box.visible)
	var view := Rect2(Vector2.ZERO, Vector2(VIEW))
	for i in open.size():
		var box: SliceHudPanel = open[i]
		var at := box.get_global_rect()
		if not view.encloses(at):
			_fail("%s: panel %d leaves the view: %s" % [what, i, at])
		# The lines and bars themselves, not the group the panels ask: one that is missing there must be seen.
		for node in _hud.get_children():
			if not (node is Label or node is ProgressBar) or node is SliceHudMessage:
				continue
			var line := node as Control
			var drawn := Rect2(line.global_position, line.get_combined_minimum_size())
			if line.is_visible_in_tree() and not (line is Label and (line as Label).text == "") and drawn.intersects(at):
				_fail("%s: panel %d at %s covers a status line at %s" % [what, i, at, drawn])
		for other: SliceHudPanel in open.slice(i + 1):
			if other.get_global_rect().intersects(at):
				_fail("%s: panel %d at %s covers another at %s" % [what, i, at, other.get_global_rect()])
		if not contrast:
			if fails == _fails:
				print("[PASS] %s: panel %d at %s" % [what, i, at])
			continue
		var least := _least_contrast(box)
		if least["ratio"] < LEAST_CONTRAST:
			_fail("%s: %.2f:1 for %s over a %s view" % [what, least["ratio"], least["text"], least["view"]])
		elif fails == _fails:
			print("[PASS] %s: panel %d at %s, least contrast %.2f:1" % [what, i, at, least["ratio"]])


## The settings menu and the talk line stand on the same colour.
func _same_look() -> void:
	var menu := SliceHudPanel.THEME.get_stylebox("panel", "PanelContainer") as StyleBoxFlat
	var hud := SliceHudPanel.THEME.get_stylebox("panel", "HudPanel") as StyleBoxFlat
	if menu.bg_color != hud.bg_color:
		_fail("the menus' and the panels' colours differ: %s, %s" % [menu.bg_color, hud.bg_color])


## The text of `box` that is hardest to read: {ratio, text, view}.
func _least_contrast(box: SliceHudPanel) -> Dictionary:
	var worst := {"ratio": INF, "text": "", "view": ""}
	var style := box.get_theme_stylebox("panel") as StyleBoxFlat
	for view: String in VIEWS:
		var ground: Color = (VIEWS[view] as Color).blend(style.bg_color)
		for node in box.find_children("*", "Control", true, false):
			var control := node as Control
			for state in _states(control):
				var dim := _dim(control, box)
				var on := ground
				if state["style"] is StyleBoxFlat:
					on = on.blend(_dimmed((state["style"] as StyleBoxFlat).bg_color, dim))
				var ratio := _ratio(on.blend(_dimmed(state["color"], dim)), on)
				if ratio < worst["ratio"]:
					worst = {"ratio": ratio, "text": state["name"], "view": view}
	return worst


## How `control` can show its text: `[{name, color, style}]`.
func _states(control: Control) -> Array:
	if control is Label:
		return [{"name": "\"%s\"" % (control as Label).text.strip_edges(), "color": control.get_theme_color("font_color"), "style": null}]
	if control is LineEdit:
		var field := control.get_theme_stylebox("normal")
		return [{"name": "typed text", "color": control.get_theme_color("font_color"), "style": field},
			{"name": "the field's hint", "color": control.get_theme_color("font_placeholder_color"), "style": field}]
	if not control is Button:
		return []
	var button := control as Button
	var out := []
	var states := {"disabled": "font_disabled_color"} if button.disabled else {"normal": "font_color",
		"hover": "font_hover_color", "pressed": "font_pressed_color", "focus": "font_focus_color"}
	for state: String in states:
		# A flat button draws no box at rest; with the focus it draws the box of its state under an outline.
		var box := "normal" if state == "focus" else state
		var drawn: StyleBox = null if button.flat and box in ["normal", "disabled"] else button.get_theme_stylebox(box)
		out.append({"name": "button \"%s\", %s" % [button.text, state], "color": button.get_theme_color(states[state]),
			"style": drawn})
	return out


## The dimming of `control` and of everything it stands in, up to `box`.
func _dim(control: Control, box: Control) -> Color:
	var dim := control.self_modulate
	var node: Node = control
	while node is CanvasItem and node != box.get_parent():
		dim *= (node as CanvasItem).modulate
		node = node.get_parent()
	return dim


static func _dimmed(color: Color, dim: Color) -> Color:
	return color * dim


## WCAG 2.2's contrast ratio of two opaque colours.
static func _ratio(a: Color, b: Color) -> float:
	var la := _luminance(a)
	var lb := _luminance(b)
	return (maxf(la, lb) + 0.05) / (minf(la, lb) + 0.05)


## WCAG 2.2's relative luminance: 0.2126 R + 0.7152 G + 0.0722 B of the linear channels.
static func _luminance(c: Color) -> float:
	return 0.2126 * _linear(c.r) + 0.7152 * _linear(c.g) + 0.0722 * _linear(c.b)


static func _linear(channel: float) -> float:
	return channel / 12.92 if channel <= 0.04045 else pow((channel + 0.055) / 1.055, 2.4)


func _notices(count: int) -> Array:
	var out := []
	for i in count:
		out.append({"id": str(i), "title": "news.street  ·  Hana Sato  ·  until day 1  9:00 AM",
			"lines": ["Notice %d. Fresh tulips today, until they are gone." % i]})
	return out


func _seen() -> MineWorldObservation:
	var here := {"place": {"entity": "1", "entity_type": "place"}, "local": {"x": 0, "y": 0, "z": 0}, "facing": null}
	var entities := []
	for id in [ME, GRACE]:
		entities.append({"id": id, "entity_type": "person", "location": here, "tags": [], "components": []})
	return MineWorldObservation.new({"observer": ME, "at": 100, "self_location": here, "entities": entities,
		"relations": [], "events": [], "affordances": []})


func _fail(said: String) -> void:
	_fails += 1
	print("[FAIL] " + said)
