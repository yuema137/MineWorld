## The message at the bottom centre: the camera's name, a server's answer. It fades after a moment.
##
## It gives way to everything (#1082): it stands at the bottom centre, or, while an open panel or the typed line is
## there, at the free place nearest to it (`SliceHudPanel.spot`), so that an answer can be read while the menu it
## answers is still open. Once there it stays while that place is free, so it does not jump while it is read. A long
## one wraps.
class_name SliceHudMessage
extends Label

const HOLD_S := 1.6
const FADE_S := 0.6
## A text just wrapped, here or in what it gives way to, has its true height only a frame later.
const SETTLE_FRAMES := 3
const FONT_PX := 30
const WIDEST_PX := 800.0
## How far above the lower edge it ends when nothing is in the way.
const BOTTOM_PX := 120.0

var _tween: Tween = null
## How many more frames it looks for the nearest place before it stays.
var _settling := 0


func _init() -> void:
	auto_translate_mode = Node.AUTO_TRANSLATE_MODE_DISABLED
	horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	ControlsHud._style(self, FONT_PX)
	modulate.a = 0.0
	# After the panels, whose places it reads.
	process_priority = 100


func show_text(said: String) -> void:
	_stop()
	text = said
	modulate.a = 1.0
	_settling = SETTLE_FRAMES
	_place()
	_tween = create_tween()
	_tween.tween_interval(HOLD_S)
	_tween.tween_property(self, "modulate:a", 0.0, FADE_S)


func drop() -> void:
	_stop()
	text = ""
	modulate.a = 0.0


func _stop() -> void:
	if _tween != null:
		_tween.kill()


## A panel may open or close while it shows.
func _process(_delta: float) -> void:
	if modulate.a > 0.0:
		_place()


func _place() -> void:
	var view := get_viewport().get_visible_rect().size
	var drawn := get_theme_font("font").get_multiline_string_size(text, HORIZONTAL_ALIGNMENT_LEFT, -1, FONT_PX)
	size = Vector2(minf(ceilf(drawn.x) + 2.0, WIDEST_PX), 0.0)
	size.y = get_combined_minimum_size().y
	var near := Vector2((view.x - size.x) / 2.0, view.y - BOTTOM_PX - size.y)
	var taken: Array[Rect2] = []
	for node in get_tree().get_nodes_in_group(SliceHudPanel.OVER) + get_tree().get_nodes_in_group(SliceHudPanel.STATUS):
		if (node as Control).is_visible_in_tree():
			taken.append((node as Control).get_global_rect())
	var here := get_rect()
	if taken.any(func(there: Rect2) -> bool: return there.intersects(here)):
		_settling = SETTLE_FRAMES
	if _settling > 0:
		_settling -= 1
		position = SliceHudPanel.spot(size, near, taken, view)
