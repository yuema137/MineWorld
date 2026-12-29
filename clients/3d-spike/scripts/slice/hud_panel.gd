## A panel over the game view: the notice board, the menus, the shop panel and the inspect panel (#1074).
##
## One look for all of them, `hud_panels.tres`: opaque enough that text reads at the contrast WCAG 2.2
## asks for (SC 1.4.3, 4.5:1) over any view. One rule for where they stand: as near as possible to the place the
## panel wants, clear of the status lines and of the panels it names, inside the view. Both are checked by
## `scripts/checks/hud_panels_check.gd`.
class_name SliceHudPanel
extends PanelContainer

## The panel stands somewhere else now.
signal moved

const THEME := preload("res://scripts/slice/hud_panels.tres")
## The status lines and their bars: whatever is in this group is never covered.
const STATUS := &"hud_status"
## What lies over the game view while it is open, the panels, the typed line and what people say: the message gives way to it.
const OVER := &"hud_over"
## An act the world does not grant now, and one this client cannot send: dimmed, and still readable.
const UNAVAILABLE_ALPHA := 0.7
const DISABLED_ALPHA := 0.55
## The free space to the edge of the view, and to what the panel stands clear of.
const EDGE_PX := 12.0
const GAP_PX := 12.0
## A line of a menu or of the inspect panel wraps beyond this width.
const LINE_WIDTH := 480.0
## A panel that scrolls may be this low where the room is short: a title and some eight lines.
const LEAST_SCROLLED := 240.0

## func(size: Vector2, view: Vector2) -> Vector2: where the top left corner should be when nothing is in the way.
var wanted: Callable
## Other panels this one stands clear of while they are visible; set by `give_way`.
var clear_of: Array[SliceHudPanel] = []
## A panel whose content scrolls may be as low as this many pixels; 0 for one that keeps its height.
var least_height := 0.0
## func() -> float: the height its content would have beyond what is drawn; none for a panel that does not scroll.
var cut_off := Callable()
var _placed_for: Array = []


func _init(a_wanted: Callable) -> void:
	wanted = a_wanted
	theme = THEME
	theme_type_variation = &"HudPanel"


## Each of `panels` stands clear of every one before it, and of none after it. So two panels never make way for each
## other, which would push them to and fro.
static func give_way(panels: Array[SliceHudPanel]) -> void:
	for i in panels.size():
		panels[i].clear_of = panels.slice(0, i)
		# Placed after them in each frame, whichever was made first: it reads where they stand now.
		panels[i].process_priority = i


## Makes the panel scroll what does not fit: `scroll` holds the lines and stands somewhere in the panel.
func scrolls(scroll: MineWorldFittedScroll) -> void:
	least_height = LEAST_SCROLLED
	cut_off = scroll.cut_off
	moved.connect(scroll.fit)


## Wraps `line`, a label or a button that stands in its panel already, when its text is wider than a line may be.
static func wrap(line: Control) -> void:
	if line.get_combined_minimum_size().x > LINE_WIDTH:
		line.set("autowrap_mode", TextServer.AUTOWRAP_WORD_SMART)
		line.custom_minimum_size.x = LINE_WIDTH


func _ready() -> void:
	add_to_group(OVER)
	visibility_changed.connect(place, CONNECT_DEFERRED)


## The status lines and the content change while a panel is open. Once in a frame and not at every change of size:
## a place that changes the size, which changes the place, must never hold up the frame.
func _process(_delta: float) -> void:
	place()


## Puts the panel where it belongs for its size and for what is on the screen now.
func place() -> void:
	if not is_visible_in_tree():
		return
	var needed := get_combined_minimum_size()
	if size != needed:
		size = needed
	var view := get_viewport().get_visible_rect().size
	var taken := taken_by_others()
	var near: Vector2 = wanted.call(needed, view)
	var whole := needed + Vector2(0.0, cut_off.call() if cut_off.is_valid() else 0.0)
	var now := [whole, view, near, taken]
	if now == _placed_for:
		return
	_placed_for = now
	var at := spot(whole, near, taken, view, least_height)
	if at != position:
		position = at
		moved.emit()
		size = get_combined_minimum_size()


## The rectangles the panel may not cover: the status lines shown now and the panels it stands clear of.
func taken_by_others() -> Array[Rect2]:
	var out: Array[Rect2] = []
	for node in get_tree().get_nodes_in_group(STATUS):
		var line := node as Control
		if line.is_visible_in_tree() and not (line is Label and (line as Label).text == ""):
			# Not `size`: a label keeps the width of a longer text it held before.
			out.append(Rect2(line.global_position, line.get_combined_minimum_size()))
	for panel in clear_of:
		if panel.is_visible_in_tree():
			out.append(panel.get_global_rect())
	return out


## The free place nearest to `near` for a box of `box` pixels in `view`: at `near` itself, or against an edge of
## something `taken` or of the view. A box with a `least` height may end at the edge of the view instead of
## keeping its height. When there is no free place, `near` moved into the view.
static func spot(box: Vector2, near: Vector2, taken: Array[Rect2], view: Vector2, least := 0.0) -> Vector2:
	var low := Vector2(EDGE_PX, EDGE_PX)
	var last := (view - low - box).max(low)
	var home := near.clamp(low, last)
	var xs := [home.x, low.x, last.x]
	var ys := [home.y, low.y, last.y]
	for t in taken:
		xs.append_array([t.end.x + GAP_PX, t.position.x - GAP_PX - box.x])
		ys.append_array([t.end.y + GAP_PX, t.position.y - GAP_PX - box.y])
	var best := home
	var best_distance := INF
	for y: float in ys:
		var height := box.y if least <= 0.0 else minf(box.y, maxf(view.y - EDGE_PX - y, least))
		if y < low.y or y + height > view.y - EDGE_PX + 0.5:
			continue
		for x: float in xs:
			var at := Vector2(x, y)
			if x < low.x or x + box.x > view.x - EDGE_PX + 0.5 or at.distance_to(near) >= best_distance:
				continue
			var there := Rect2(at, Vector2(box.x, height))
			if not taken.any(func(t: Rect2) -> bool: return t.intersects(there)):
				best = at
				best_distance = at.distance_to(near)
	return best
