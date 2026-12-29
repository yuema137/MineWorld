extends CanvasLayer

## The notice board, toggled by N (S31-e §5.9; `clients/shared/TRADE.md` §5.5): the current notices of the
## topics I follow or publish, exactly as the `notice-board` record lists them, worded by the shared trade
## module. The record is the authority on what is current: nothing here reads a clock against a notice.
## Above them, for each topic I may publish on, the world's limit and my own last posts (#926), and a button to
## write a text notice (#1021): above, so that a long board cannot push the button out of the view.
##
## The badge counts the notices in the record that were not there when the board was last opened; that set
## is presentation memory, dropped when the world is another one.

const Words := preload("res://scripts/hud/words.gd")

## The board's rows changed (on opening, and when a frame changes them while open), for the harness.
signal shown(rows: Array, badge: int)

var trade: MineWorldTrade
## Asks for the text and the time of a notice, and sends it through `intents`.
var form: MineWorldNoticeForm
var rows: Array = []
## What the world tells me of the topics I may publish on (`MineWorldTrade.publishing_rows`).
var publishing: Array = []
## Every topic the world tells me of (`MineWorldTrade.following_rows`).
var following: Array = []
var _seen := {}
var _instance := ""
var _latest: MineWorldObservation = null
var _signature := ""
var _box: PanelContainer
var _column: VBoxContainer
## Holds the lines: a board taller than the view scrolls (#1048).
var scroll: MineWorldFittedScroll


func _ready() -> void:
	layer = 91
	_box = PanelContainer.new()
	var style := StyleBoxFlat.new()
	style.bg_color = Color(0.99, 0.97, 0.92, 0.94)
	style.set_corner_radius_all(8)
	style.set_content_margin_all(12)
	_box.add_theme_stylebox_override("panel", style)
	_box.position = Vector2(20, 150)
	_column = VBoxContainer.new()
	_column.add_theme_constant_override("separation", 4)
	scroll = MineWorldFittedScroll.new(_column)
	_box.add_child(scroll)
	add_child(_box)
	_box.visible = false


func is_shown() -> bool:
	return _box.visible


## Where the board is drawn, for the harness.
func box_rect() -> Rect2:
	return _box.get_global_rect()


## A different world: the seen set goes.
func reset(instance: String) -> void:
	if instance != _instance:
		_instance = instance
		_seen.clear()
		form.reset()


## N: shows or hides the board; showing it marks every notice in it as seen.
func toggle() -> void:
	_box.visible = not _box.visible
	_signature = ""
	if _latest != null:
		refresh(_latest)


## How many notices the record holds that were not there when the board was last opened.
func badge() -> int:
	var fresh := 0
	for row in rows:
		if not _seen.has(row["id"]):
			fresh += 1
	return fresh


## Rebuilds the rows from a frame; every notice of the record is listed.
func refresh(observation: MineWorldObservation) -> void:
	_latest = observation
	rows = trade.board_rows(observation, Words.currency, func(at: int) -> String: return Words.day_time(at))
	publishing = trade.publishing_rows(observation, func(at: int) -> String: return Words.day_time(at))
	following = trade.following_rows(observation)
	if _box.visible:
		for row in rows:
			_seen[row["id"]] = true
	var signature := JSON.stringify([_box.visible, rows, MineWorldTrade.report(publishing), MineWorldTrade.report(following), badge()])
	if signature == _signature:
		return
	_signature = signature
	_draw(observation)
	shown.emit(rows, badge())


## The button that follows `topic` or no longer does, while the board is open; null when the world offers neither.
func follow_button(topic: String) -> Button:
	for node in _column.get_children():
		if node.has_meta("follows") and not node.is_queued_for_deletion() and node.get_meta("follows") == topic:
			return node
	return null


## The player pressed button `b` of publishing row `r` (a click, or the harness): the form asks for the rest.
func press(r: int, b: int) -> void:
	if r < 0 or r >= publishing.size() or b < 0 or b >= publishing[r]["buttons"].size():
		return
	form.write(publishing[r]["buttons"][b])


func _draw(observation: MineWorldObservation) -> void:
	for child in _column.get_children():
		child.queue_free()
	if not _box.visible:
		return
	_column.add_child(_label(Words.text("panel.board"), 15, Color("6b4e2e")))
	for r in publishing.size():
		_draw_row(publishing[r])
		for b in publishing[r]["buttons"].size():
			var button := _button(publishing[r], publishing[r]["buttons"][b])
			button.pressed.connect(press.bind(r, b))
			_column.add_child(button)
	if not MineWorldTrade.has_board(observation) or rows.is_empty():
		_column.add_child(_label(Words.text("board.empty"), 13, Color("7a6650")))
	for row in rows:
		_draw_row(row)
	_draw_following()


## Every topic the world tells me of, whether I follow it, and a button to change that (#1045): below the notices,
## so that a long list of topics hides none of them.
func _draw_following() -> void:
	if following.is_empty():
		return
	_column.add_child(_label(Words.text("board.follow.title"), 13, Color("7a6650")))
	for row: Dictionary in following:
		_draw_row(row)
		for b: Dictionary in row["buttons"]:
			var button := _button(row, b)
			button.set_meta("follows", row["topic"])
			# Nothing to type: the request is the topic. A refusal is shown like every other.
			button.pressed.connect(func() -> void: form.send.call(b["affordance"], b["fill"]))
			_column.add_child(button)


## The server's verdict, shown: greyed, never hidden and never disabled.
func _button(row: Dictionary, said: Dictionary) -> Button:
	var button := Button.new()
	button.text = said["label"]
	if row["available"] == false:
		button.modulate = Color(1, 1, 1, 0.55)
	return button


func _draw_row(row: Dictionary) -> void:
	_column.add_child(_label(row["title"], 13, Color("6b4e2e")))
	for line in row["lines"]:
		_column.add_child(MineWorldMenuLines.indented(_label(line, 13, Color("3b2c1e"))))


static func _label(said: String, size: int, colour: Color) -> Label:
	var label := Label.new()
	label.text = said
	label.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	label.custom_minimum_size = Vector2(360, 0)
	label.add_theme_font_size_override("font_size", size)
	label.add_theme_color_override("font_color", colour)
	return label
