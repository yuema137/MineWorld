## The notice board of the connected slice, opened with N (S31-e §5.9; `clients/shared/TRADE.md` §5.5).
##
## The current notices of the topics you follow or publish, exactly as the `notice-board` record lists them,
## worded by the shared trade module, in the HUD's light-on-dark panel. The record is the authority on what
## is current: nothing here reads a clock against a notice. While it is open it holds the game through the
## slice's one input gate, like the menus (D-16d-9). Above the notices, for each topic you may publish on,
## stand the world's limit and your own last posts (#926), and a button to write a text notice (#1021): above,
## so that a long board cannot push the button out of the view.
##
## The badge counts the notices the record holds that were not there when the board was last opened; that
## set is presentation memory, dropped when the world is another one.
class_name SliceBoardPanel
extends CanvasLayer

signal opened
signal closed
## The board's rows changed, for the probe.
signal shown(rows: Array, badge: int)

const ROW_PX := 15
const TITLE_PX := 18
## How wide a line may be before it wraps: a notice and the list of my posts can both be long.
const LINE_WIDTH := 480.0
## The board scrolls, so it may be this low where the room is short.
const LEAST_HEIGHT := 240.0

var link: SliceLink
var trade: MineWorldTrade
## Asks for the text and the time of a notice, and sends it through `SliceIntents`.
var form: MineWorldNoticeForm
var rows: Array = []
## What the world tells me of the topics I may publish on (`MineWorldTrade.publishing_rows`).
var publishing: Array = []
## Every topic the world tells me of (`MineWorldTrade.following_rows`).
var following: Array = []
var _seen := {}
var _instance := ""
var _signature := ""
var _box: SliceHudPanel
var _column: VBoxContainer
## Holds the lines: a board taller than the view scrolls (#1048).
var scroll: MineWorldFittedScroll


func _ready() -> void:
	layer = 21
	# At the right: the status lines are at the left (#1074).
	_box = SliceHudPanel.new(func(box: Vector2, view: Vector2) -> Vector2: return Vector2(view.x - box.x, 0.0))
	_box.least_height = LEAST_HEIGHT
	_column = VBoxContainer.new()
	_column.add_theme_constant_override("separation", 4)
	scroll = MineWorldFittedScroll.new(_column)
	_box.add_child(scroll)
	_box.cut_off = scroll.cut_off
	_box.moved.connect(scroll.fit)
	add_child(_box)
	_box.visible = false


func is_open() -> bool:
	return _box.visible


func boxes() -> Array[SliceHudPanel]:
	return [_box]


## Where the board is drawn, for the probe.
func box_rect() -> Rect2:
	return _box.get_global_rect()


## N, as a player presses it. Held, like every gameplay key, while the settings menu is open.
func _unhandled_input(event: InputEvent) -> void:
	if event is InputEventKey and event.pressed and not event.echo \
			and (event as InputEventKey).physical_keycode == KEY_N and link != null and link.client != null:
		toggle()
		get_viewport().set_input_as_handled()


func toggle() -> void:
	if is_open():
		close()
		return
	_box.visible = true
	Input.mouse_mode = Input.MOUSE_MODE_VISIBLE
	opened.emit()
	_signature = ""
	refresh(link.client.latest)


func close() -> void:
	if not is_open():
		return
	_box.visible = false
	closed.emit()
	_signature = ""
	refresh(link.client.latest)


## How many notices the record holds that were not there when the board was last opened.
func badge() -> int:
	var fresh := 0
	for row in rows:
		if not _seen.has(row["id"]):
			fresh += 1
	return fresh


## Rebuilds the rows from a frame; every notice of the record is listed.
func refresh(obs: MineWorldObservation) -> void:
	if obs == null:
		return
	var instance := link.client.world_instance()
	if instance != _instance:
		_instance = instance
		_seen.clear()
		form.reset()
	rows = trade.board_rows(obs, MineWorldMoney.currency_of(obs),
		func(at: int) -> String: return MineWorldClockFormat.day_time(at))
	publishing = trade.publishing_rows(obs, func(at: int) -> String: return MineWorldClockFormat.day_time(at))
	following = trade.following_rows(obs)
	if is_open():
		for row in rows:
			_seen[row["id"]] = true
	var signature := JSON.stringify([is_open(), rows, MineWorldTrade.report(publishing), MineWorldTrade.report(following), badge()])
	if signature == _signature:
		return
	_signature = signature
	_draw(obs)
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


func _draw(obs: MineWorldObservation) -> void:
	for child in _column.get_children():
		_column.remove_child(child)
		child.queue_free()
	if not is_open():
		return
	_column.add_child(_label(MineWorldText.text("panel.board"), TITLE_PX))
	for r in publishing.size():
		_draw_row(publishing[r])
		for b in publishing[r]["buttons"].size():
			var button := _button(publishing[r], publishing[r]["buttons"][b])
			button.pressed.connect(press.bind(r, b))
			_column.add_child(button)
	if not MineWorldTrade.has_board(obs) or rows.is_empty():
		_column.add_child(_label(MineWorldText.text("board.empty"), ROW_PX))
	for row in rows:
		_draw_row(row)
	_draw_following()


## Every topic the world tells me of, whether I follow it, and a button to change that (#1045): below the notices,
## so that a long list of topics hides none of them.
func _draw_following() -> void:
	if following.is_empty():
		return
	_column.add_child(_label(MineWorldText.text("board.follow.title"), ROW_PX))
	for row: Dictionary in following:
		_draw_row(row)
		for b: Dictionary in row["buttons"]:
			var button := _button(row, b)
			button.set_meta("follows", row["topic"])
			# Nothing to type: the request is the topic. A refusal is shown like every other.
			button.pressed.connect(func() -> void: form.send.call(b["affordance"], b["fill"]))
			_column.add_child(button)


## The server's verdict, shown: dimmed, never hidden and never disabled.
func _button(row: Dictionary, said: Dictionary) -> Button:
	var button := Button.new()
	button.text = said["label"]
	button.add_theme_font_size_override("font_size", ROW_PX)
	if row["available"] == false:
		button.modulate = Color(1, 1, 1, SliceHudPanel.UNAVAILABLE_ALPHA)
	return button


func _draw_row(row: Dictionary) -> void:
	_column.add_child(_label(row["title"], ROW_PX))
	for line in row["lines"]:
		_column.add_child(_label("    " + line, ROW_PX))


func _label(said: String, size: int) -> Label:
	var l := Label.new()
	l.auto_translate_mode = Node.AUTO_TRANSLATE_MODE_DISABLED
	l.text = said
	l.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	l.custom_minimum_size = Vector2(LINE_WIDTH, 0)
	ControlsHud._style(l, size)
	return l
