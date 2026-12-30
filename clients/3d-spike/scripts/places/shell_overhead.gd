## What a plainly drawn room has overhead (`places/shells.yaml`, `PRESENTATION.md` §6; #1150): how high it is, its ceiling, and
## its lamps with the room's own probe. `SliceShells` draws them with the room; which lamps burn now is `SliceShellLamps`'.
##
## The world knows neither. A lamp burns day and night whoever is in, so nothing here says anything about the world.
class_name SliceShellOverhead
extends RefCounted

## A field the file leaves out (`packages/src/shells/overhead.rs` states the same).
const LEFT_OUT := {"thick_m": 0.1, "at_most": 8, "clear_m": 0.3, "fade_s": 0.5, "linger_s": 1.0, "shadow": true}
const UNDER_M := 0.3
## The lowest ceiling that is drawn, and how near under it a lamp may hang at most, metres (the packages crate refuses the same).
const LOWEST_M := 2.3
const CLOSE_M := 0.1
const NEEDED := ["spacing_m", "colour", "energy", "range_m"]
## The one form and the one kind that are drawn.
const FORM := "flat"
const KIND := "ceiling"
## A lamp's drawn shade, just over its light: radius and height.
const SHADE_R := 0.16
const SHADE_H := 0.06
const SHADE_GLOW := 2.0
## How near each other the points lie that are tried where nothing is clear of the solids.
const TRY_M := 0.1


## The height of the room of `shape` in `style`, metres: its walls', and under a ceiling the ceiling's own or the highest
## solid's, whichever is higher. The colliders' height where the style draws no walls.
static func height(style: Dictionary, shape: Dictionary) -> float:
	if style.get("wall") == null:
		return SliceClientBodies.WALL_TALL
	var tall := float(style["wall"].get("height_m", SliceClientBodies.WALL_TALL))
	if not has_ceiling(style):
		return tall
	tall = float(style["ceiling"].get("height_m", tall))
	for s in _solids(shape):
		tall = maxf(tall, float(s.get("height", 0)) / 1000.0)
	return tall


## Where the room ends upwards, the ceiling's slab included.
static func top(style: Dictionary, shape: Dictionary) -> float:
	return height(style, shape) + (thickness(style) if has_ceiling(style) else 0.0)


static func thickness(style: Dictionary) -> float:
	return float(style["ceiling"].get("thick_m", LEFT_OUT["thick_m"]))


## Whether `style` has a ceiling that can be drawn: it lies on walls, and nobody bumps against it.
static func has_ceiling(style: Dictionary) -> bool:
	return style.get("wall") != null and style.get("ceiling") != null and style["ceiling"].get("form", FORM) == FORM \
		and _asked_height(style) >= LOWEST_M


## The height the pack asks for, before the solids of a place raise it.
static func _asked_height(style: Dictionary) -> float:
	return float(style["ceiling"].get("height_m", style["wall"].get("height_m", SliceClientBodies.WALL_TALL)))


static func has_lamps(style: Dictionary) -> bool:
	return has_ceiling(style) and style.get("lamps") != null and style["lamps"].get("kind", KIND) == KIND \
		and NEEDED.all(func(field: String) -> bool: return style["lamps"].has(field)) \
		and float(style["lamps"].get("up_m", 0.0)) <= _asked_height(style) - CLOSE_M


## The height of the lamps over the floor.
static func lamp_height(style: Dictionary, shape: Dictionary) -> float:
	return float(style["lamps"].get("up_m", height(style, shape) - UNDER_M))


## Where the lamps of `style` hang in the room of `shape`, metres in the place's frame: evenly along each side, as many as its
## length holds of `spacing_m`, and no more than `at_most` altogether (the spacing grows until it is so). Where a lamp would
## hang in a solid it hangs at the nearest point `clear_m` clear of all of them, and where there is no such point, at the one
## farthest from them.
static func lamp_points(style: Dictionary, shape: Dictionary) -> Array[Vector2]:
	var lamps: Dictionary = style["lamps"]
	var floor_d: Dictionary = shape.get("floor", {})
	var lo := SliceShells._m(floor_d.get("min", {}))
	var hi := SliceShells._m(floor_d.get("max", {}))
	var size := hi - lo
	var spacing := float(lamps["spacing_m"])
	var n := Vector2i(maxi(1, roundi(size.x / spacing)), maxi(1, roundi(size.y / spacing)))
	while n.x * n.y > int(lamps.get("at_most", LEFT_OUT["at_most"])):
		# the spacing at which one side holds a lamp less; the smaller of the two comes first
		var less_x := size.x / (n.x - 0.5) if n.x > 1 else INF
		var less_y := size.y / (n.y - 0.5) if n.y > 1 else INF
		if less_x <= less_y:
			n.x -= 1
		if less_y <= less_x:
			n.y -= 1
	var up := lamp_height(style, shape)
	var room := Rect2(lo, size)
	var blocks: Array[Rect2] = []
	for s in _solids(shape):
		if float(s.get("height", 0)) / 1000.0 > up - SHADE_H:
			var a := SliceShells._m(s.get("min", {}))
			blocks.append(Rect2(a, SliceShells._m(s.get("max", {})) - a))
	var out: Array[Vector2] = []
	for x in n.x:
		for y in n.y:
			out.append(_beside(lo + size * Vector2((x + 0.5) / n.x, (y + 0.5) / n.y), room, blocks,
				float(lamps.get("clear_m", LEFT_OUT["clear_m"]))))
	return out


static func _beside(p: Vector2, room: Rect2, blocks: Array[Rect2], clear: float) -> Vector2:
	var in_one := func(b: Rect2) -> bool: return _apart(p, b) < SHADE_R
	if not blocks.any(in_one):
		return p
	# the nearest free point lies on the edge of a grown solid or where two such edges cross
	var keep := maxf(clear, SHADE_R)
	var xs := [p.x]
	var ys := [p.y]
	for b in blocks:
		var g := b.grow(keep)
		xs.append_array([g.position.x, g.end.x])
		ys.append_array([g.position.y, g.end.y])
	var inner := room.grow(-SHADE_R)
	var best := Vector2(INF, INF)
	for x: float in xs:
		for y: float in ys:
			var q := Vector2(x, y)
			var free := q.clamp(inner.position, inner.end) == q \
				and blocks.all(func(b: Rect2) -> bool: return _apart(q, b) >= keep - 1e-4)
			if free and q.distance_to(p) < best.distance_to(p):
				best = q
	return best if best.x < INF else _farthest(inner, blocks)


## The point of `room` farthest from every one of `blocks`.
static func _farthest(room: Rect2, blocks: Array[Rect2]) -> Vector2:
	var best := room.get_center()
	var far := -INF
	for x in ceili(room.size.x / TRY_M) + 1:
		for y in ceili(room.size.y / TRY_M) + 1:
			var q := (room.position + Vector2(x, y) * TRY_M).min(room.end)
			var near := INF
			for b in blocks:
				near = minf(near, _apart(q, b))
			if near > far:
				far = near
				best = q
	return best


## How far `p` is from `b`; less than nothing inside it.
static func _apart(p: Vector2, b: Rect2) -> float:
	var over := (p - b.get_center()).abs() - b.size * 0.5
	return over.max(Vector2.ZERO).length() + minf(maxf(over.x, over.y), 0.0)


static func _solids(shape: Dictionary) -> Array:
	var solids: Variant = shape.get("solids", [])
	return solids.filter(func(s: Variant) -> bool: return typeof(s) == TYPE_DICTIONARY) if typeof(solids) == TYPE_ARRAY else []


## Hangs the lamps of the room and its probe under `node`; the switch that turns them on and off, or null without lamps and
## without a ceiling.
static func light(node: Node3D, shape: Dictionary, origin: Vector3, style: Dictionary) -> SliceShellLamps:
	if not has_ceiling(style):
		return null
	var out := SliceShellLamps.new()
	out.name = "Lamps"
	var tall := height(style, shape)
	var floor_d: Dictionary = shape.get("floor", {})
	var a := SliceShells._at(origin, SliceShells._m(floor_d.get("min", {})))
	var b := SliceShells._at(origin, SliceShells._m(floor_d.get("max", {})))
	var box := AABB(a, Vector3.ZERO).expand(b).expand(a + Vector3(0.0, tall, 0.0))
	out.room = box
	out.probe = DepictionLight.interior_probe(box)
	out.add_child(out.probe)
	if has_lamps(style):
		var l: Dictionary = style["lamps"]
		out.fade_s = float(l.get("fade_s", LEFT_OUT["fade_s"]))
		out.linger_s = float(l.get("linger_s", LEFT_OUT["linger_s"]))
		out.lit_m = float(l["range_m"])
		out.energy = float(l["energy"])
		var colour := Color.html(String(l["colour"]))
		var up := lamp_height(style, shape)
		for p in lamp_points(style, shape):
			var at := SliceShells._at(origin, p) + Vector3(0.0, up, 0.0)
			var lamp := OmniLight3D.new()
			lamp.light_color = colour
			lamp.light_energy = out.energy
			lamp.omni_range = out.lit_m
			lamp.omni_attenuation = DepictionInteriors.ATTENUATION
			lamp.shadow_enabled = bool(l.get("shadow", LEFT_OUT["shadow"]))
			lamp.position = at
			out.add_child(lamp)
			out.lamps.append(lamp)
			var shade := Build.cyl(out, at + Vector3(0.0, 0.01, 0.0), SHADE_R, SHADE_R, SHADE_H - 0.01, Mats.emissive(colour, SHADE_GLOW))
			shade.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	node.add_child(out)
	return out
