## The on-screen controls, shared by the promenade and the slice so the two
## cannot drift apart again (they did: both said "F5 camera", and on a Mac F5 is
## a media key unless Fn is held, so the operator could not find the camera
## switch at all).
##
## Three things:
##   - the controls line, top left, always visible;
##   - the current camera, under it;
##   - a centred toast naming the camera mode when it changes, which fades after
##     a couple of seconds -- the thing that tells a first-time player that a
##     key press did something.
##
## Appearance only. It reads `Player.camera_mode_changed` and decides nothing
## about the world.
##
## Every line is a catalog key of the shared settings module (S20,
## `clients/shared/SETTINGS.md` §6), rendered again when the language changes.
## The promenade loads no settings, so `attach` loads the shared catalogs (in
## English) if nothing has.
class_name ControlsHud
extends CanvasLayer

## The controls line: the slice's Esc opens the settings menu; the promenade's
## releases the mouse, as it always has.
const CONTROLS_MENU := "hint.controls_menu"
const CONTROLS_MOUSE := "hint.controls"

## The status lines under the camera line: how far in from either side, where the first stands, and the next.
const LINE_X := 18.0
const FIRST_LINE_Y := 62.0
const LINE_STEP := 24.0

## Display names' keys, by CameraRig.MODE_NAMES. Wording is presentation.
const MODE_TITLES := {
	"first person": "camera.first_person",
	"third person rear": "camera.third_rear",
	"third person front": "camera.third_front",
}

var _controls: Label
var _controls_key := CONTROLS_MOUSE
var _mode: Label
var _mode_name := ""
var _toast: SliceHudMessage
var _lines: Array[Label] = []
## What the status lines said, and the width they had, when they were last given their places.
var _placed_for: Array = []


static func attach(parent: Node, player: Player, esc_opens_menu := false) -> ControlsHud:
	if MineWorldText.locales().is_empty():
		MineWorldText.load_layers(SlicePack.select().dir)
	var h := ControlsHud.new()
	h._controls_key = CONTROLS_MENU if esc_opens_menu else CONTROLS_MOUSE
	parent.add_child(h)
	h._build(player)
	return h


## A language change renders the lines again and drops a toast still showing,
## so nothing is left in the old language.
func _notification(what: int) -> void:
	if what == NOTIFICATION_TRANSLATION_CHANGED and _mode != null:
		_render()
		_toast.drop()


func _render() -> void:
	_controls.text = MineWorldText.text(_controls_key)
	_mode.text = MineWorldText.text("hud.camera", {"mode": _title(_mode_name)})


func _build(player: Player) -> void:
	_controls = _line("", Vector2(18, 14), 15)
	add_child(_controls)
	_mode_name = player.rig.mode_name()
	_mode = _line("", Vector2(18, 38), 15)
	add_child(_mode)
	_render()
	_toast = SliceHudMessage.new()
	add_child(_toast)
	player.camera_mode_changed.connect(_on_mode)


## One more status line under the camera line, for a scene's own state (the
## slice's semantic place, its server connection). Lines stack downward. One that
## is wider than the view wraps, and those below it make room (#1133).
func add_line(text: String) -> Label:
	var l := _line(text, Vector2(LINE_X, FIRST_LINE_Y + LINE_STEP * _lines.size()), 15)
	_lines.append(l)
	add_child(l)
	return l


func _place_lines() -> void:
	if _lines.is_empty():
		return
	var widest := get_viewport().get_visible_rect().size.x - 2.0 * LINE_X
	var now: Array = [widest]
	for l in _lines:
		now.append(l.text)
	if now == _placed_for:
		return
	_placed_for = now
	var y := FIRST_LINE_Y
	for l in _lines:
		l.position.y = y
		y += LINE_STEP
		var drawn := l.get_theme_font("font").get_string_size(l.text, HORIZONTAL_ALIGNMENT_LEFT, -1,
			l.get_theme_font_size("font_size")).x
		var wraps := drawn > widest
		l.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART if wraps else TextServer.AUTOWRAP_OFF
		l.custom_minimum_size.x = widest if wraps else 0.0
		l.size = Vector2(l.custom_minimum_size.x, 0.0)
		if wraps:
			y += (l.get_line_count() - 1) * (l.get_line_height() + l.get_theme_constant("line_spacing"))


## A small dot at the centre of the screen: where the camera's targeting ray
## points (`SliceTargeting`). A scene that targets by ray adds it; appearance
## only, it decides nothing. A dark ring keeps it legible on a bright wall.
const RETICLE_PX := 4
const RETICLE_RING_PX := 2


func add_reticle() -> Control:
	var ring := ColorRect.new()
	ring.name = "Reticle"
	ring.color = Color(0, 0, 0, 0.55)
	var size := RETICLE_PX + 2 * RETICLE_RING_PX
	ring.set_anchors_and_offsets_preset(Control.PRESET_CENTER)
	ring.offset_left = -size / 2.0
	ring.offset_right = size / 2.0
	ring.offset_top = -size / 2.0
	ring.offset_bottom = size / 2.0
	ring.mouse_filter = Control.MOUSE_FILTER_IGNORE
	var dot := ColorRect.new()
	dot.color = Color(1, 1, 1, 0.9)
	dot.position = Vector2(RETICLE_RING_PX, RETICLE_RING_PX)
	dot.size = Vector2(RETICLE_PX, RETICLE_PX)
	dot.mouse_filter = Control.MOUSE_FILTER_IGNORE
	ring.add_child(dot)
	add_child(ring)
	_reticle = ring
	return ring


## THE AIM MARKER (step-11 §22 SD-E10, QE-5). During a throw's aim the reticle
## becomes a larger amber ring: the point the second G throws toward is where
## the centre ray meets the world, which is exactly the reticle's place. Never
## clamped to a range -- how far a throw may go is the server's. Appearance only.
const AIM_PX := 18
const AIM_COLOR := Color(1.0, 0.72, 0.25, 0.95)

var _reticle: Control = null
var _aim: Control = null


func set_aiming(on: bool) -> void:
	if _reticle == null:
		return
	if on and _aim == null:
		var ring := Panel.new()
		ring.name = "AimMarker"
		var style := StyleBoxFlat.new()
		style.bg_color = Color(0, 0, 0, 0)
		style.border_color = AIM_COLOR
		style.set_border_width_all(3)
		style.set_corner_radius_all(AIM_PX)
		ring.add_theme_stylebox_override("panel", style)
		ring.set_anchors_and_offsets_preset(Control.PRESET_CENTER)
		ring.offset_left = -AIM_PX
		ring.offset_right = AIM_PX
		ring.offset_top = -AIM_PX
		ring.offset_bottom = AIM_PX
		ring.mouse_filter = Control.MOUSE_FILTER_IGNORE
		add_child(ring)
		_aim = ring
	if _aim != null:
		_aim.visible = on


## Lines of conversation, as subtitles: bottom centre, wrapped, the newest
## CAPTION_LINES stacked, each held long enough to read -- CAPTION_BASE plus one
## second per CAPTION_CPS characters, within CAPTION_MIN..CAPTION_MAX (so a short
## line stays up beside the reply that answers it). A toast's
## 1.6 s is for "Third person"; a sentence needs longer, and a reply must not
## wipe the line it answers.
## A line that carries its world span (PR CC-d: a heard line's `until`) is held for
## the `seconds` given instead (`SliceCaptionTime`), the world's speaking time.
const CAPTION_LINES := 3
const CAPTION_BASE := 2.5
const CAPTION_CPS := 14.0
const CAPTION_MIN := 6.0
const CAPTION_MAX := 14.0

var _caption: Label = null
var _captions: Array = []          ## [text, seconds left]


func caption(text: String, seconds: float = -1.0) -> void:
	if _caption == null:
		_caption = Label.new()
		_caption.add_to_group(SliceHudPanel.OVER)
		# Lines of conversation: who said what, as the world states it — world content.
		MineWorldText.mark_world_text(_caption)
		_caption.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
		_caption.vertical_alignment = VERTICAL_ALIGNMENT_BOTTOM
		_caption.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
		_caption.set_anchors_and_offsets_preset(Control.PRESET_CENTER_BOTTOM)
		_caption.grow_vertical = Control.GROW_DIRECTION_BEGIN
		_caption.offset_left = -560
		_caption.offset_right = 560
		_caption.offset_bottom = -24
		_caption.offset_top = -24
		_style(_caption, 24)
		var bg := StyleBoxFlat.new()
		bg.bg_color = Color(0, 0, 0, 0.45)
		bg.set_content_margin_all(10)
		bg.set_corner_radius_all(6)
		_caption.add_theme_stylebox_override("normal", bg)
		add_child(_caption)
	_captions.append([text, seconds if seconds >= 0.0 else clampf(CAPTION_BASE + text.length() / CAPTION_CPS,
		CAPTION_MIN, CAPTION_MAX)])
	while _captions.size() > CAPTION_LINES:
		_captions.pop_front()
	_show_captions()


func _process(delta: float) -> void:
	_place_lines()
	if _captions.is_empty():
		return
	var before := _captions.size()
	for c in _captions:
		c[1] -= delta
	_captions = _captions.filter(func(c): return c[1] > 0.0)
	if _captions.size() != before:
		_show_captions()


func _show_captions() -> void:
	_caption.text = "\n".join(_captions.map(func(c): return c[0]))
	_caption.visible = not _captions.is_empty()


## Free-form messages from the scene (a connection state, a server answer),
## shown the same way as the camera toast.
func toast(text: String) -> void:
	_toast.show_text(text)


func _on_mode(mode_name: String) -> void:
	_mode_name = mode_name
	_render()
	toast(_title(mode_name))


static func _title(mode_name: String) -> String:
	return MineWorldText.text(MODE_TITLES[mode_name]) if MODE_TITLES.has(mode_name) else mode_name


func _line(txt: String, pos: Vector2, size: int) -> Label:
	var l := Label.new()
	# Composed or keyed: rendered by this script, never by auto-translation.
	l.auto_translate_mode = Node.AUTO_TRANSLATE_MODE_DISABLED
	l.text = txt
	l.position = pos
	# No panel covers a status line (#1074).
	l.add_to_group(SliceHudPanel.STATUS)
	_style(l, size)
	return l


static func _style(l: Label, size: int) -> void:
	l.add_theme_font_size_override("font_size", size)
	l.add_theme_color_override("font_color", Color(1, 1, 1, 0.88))
	l.add_theme_color_override("font_shadow_color", Color(0, 0, 0, 0.75))
	l.add_theme_constant_override("shadow_offset_y", 2)
	l.add_theme_constant_override("shadow_offset_x", 2)
