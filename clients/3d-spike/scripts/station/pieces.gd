## The station pieces (S29-e §5.3; `ARC-192`'s note of 2026-10-20): a bench row, a kiosk, a ticket
## window bay, a departures board and a clock. Each is a static function of its SIZES in metres and a
## STYLE, and returns a `Node3D`; none reads a kit, a place or a world, so a second building (S33-e's
## timber halt) builds the same pieces at village scale with its own materials.
##
## A piece is drawn in its own frame: the origin on the floor at its footprint's centre (a wall piece:
## at the foot of the wall face it hangs on), its FRONT toward -Z, length along X. The caller places it.
##
## style = { wood, metal, plaster, glass, accent, dark: Material } (`style_of` makes the depot's and the
## halt's). A fixture -- kiosk, window, board, clock -- carries `mw_fixture` (its field of
## `MineWorldStationState` / `MineWorldStationClock`) and is updated by `show(node, state)`: the state
## decides what it shows, and the piece decides nothing a world owns. Toggled parts are surface-material
## meshes, which `SliceBatch` leaves alone, so batching never bakes a shutter both up and down.
class_name StationPieces
extends RefCounted

const CATEGORY := "station.fitout"
## A bench's iron standards are at most this far apart (design; the NRHP's "long oak benches").
const STANDARD_PITCH := 1.5
## A seat's depth and its back's height above the seat (design; VISUAL_SLICE §3.4 seats 0.42-0.47 m).
const SEAT_DEPTH := 0.42
## The seat slats' thickness (design, as drawn since S29-e).
const SEAT_SLAB := 0.035
const BACK_RISE := 0.42
## A standard's iron leg and back post, and its armrest, across the bench (design); how far the end standards stand
## in from the bench's ends.
const STANDARD_W := 0.05
const ARMREST_W := 0.06
const END_INSET := 0.04
## The back (design): the gap between the seat and the back, its three slats (height, thickness), the first slat's
## middle over the seat and the pitch between them, and how far each slat leans back from the one below.
const BACK_GAP := 0.03
const BACK_SLAT := Vector2(0.09, 0.025)
const BACK_FIRST := 0.10
const BACK_PITCH := 0.12
const BACK_LEAN := 0.012
## The ticket window's openings: width and height above the counter (design).
const OPENING := Vector2(0.80, 0.85)
## Text: the board's heading and body size, metres per line (design: legible at 5 m).
const HEAD_M := 0.22
const BODY_M := 0.17


## The depot's materials (oak, bronze, plaster) or the halt's (`timber`: painted boards, black iron).
static func style_of(name: String) -> Dictionary:
	if name == "timber":
		return {"wood": Mats.pbr("brown_planks_09", 1.6, Color(0.78, 0.62, 0.46), 0.85),
			"metal": SlicePalette.iron(), "plaster": SlicePalette.painted(Color(0.86, 0.82, 0.70)),
			"glass": SlicePalette.dead_glass(), "accent": SlicePalette.painted(Color(0.22, 0.30, 0.24)),
			"dark": Mats.paint(Color(0.08, 0.09, 0.09), 0.7)}
	return {"wood": Mats.pbr("brown_planks_09", 1.2, Color(0.98, 0.72, 0.48), 0.70),
		"metal": SlicePalette.brass(), "plaster": SlicePalette.plaster_interior(),
		"glass": SlicePalette.dead_glass(), "accent": SlicePalette.painted(Color(0.36, 0.20, 0.12)),
		"dark": Mats.paint(Color(0.07, 0.08, 0.08), 0.7)}


static func _root(parent: Node3D, nm: String, fixture := "") -> Node3D:
	var n := Node3D.new()
	n.name = nm
	n.set_meta("mw_category", CATEGORY)
	if fixture != "":
		n.set_meta("mw_fixture", fixture)
	parent.add_child(n)
	return n


## A box whose material is on its mesh, not an override: `SliceBatch` does not merge it.
static func live_box(parent: Node3D, centre: Vector3, size: Vector3, mat: Material) -> MeshInstance3D:
	var bm := BoxMesh.new()
	bm.size = size
	bm.material = mat
	var mi := MeshInstance3D.new()
	mi.mesh = bm
	mi.position = centre
	parent.add_child(mi)
	return mi


## A world furnishing drawn by a piece (`furniture/furnishings.yaml`'s `piece`): `size` = (length,
## depth) of its footprint in the piece's own frame, `height` = its solid's height. Null for a name no
## builder has. The piece's footprint is the solid's: nothing is added beyond it but a back's lean.
## `sitters`: where the place's disclosed sit points put sitters on this piece (x along it from its middle, metres); a
## bench row then stands its standards and armrests clear of their measured zones ([method bench_layout]).
static func furnishing(parent: Node3D, piece: String, size: Vector2, height: float, style: Dictionary,
		sitters: Array = []) -> Node3D:
	match piece:
		"bench_row":
			if sitters.is_empty():
				return bench_row(parent, size.x, size.y, height, style)
			var lay := bench_layout(size.x, sitters, bench_zones(height))
			return bench_row(parent, size.x, size.y, height, style, lay["standards"], lay["arms"], lay["setback"],
				lay["fronts"], lay["posts"], lay["seat_front"])
		"kiosk":
			return kiosk(parent, size, height, style)
	return null


# --- bench row -------------------------------------------------------------------------------------

## A long oak bench `length` x `depth`, seat at `seat_h`, its back on the +Z side: a slatted seat, a
## back to `seat_h + BACK_RISE`, and an iron standard with an armrest every STANDARD_PITCH at most.
## `standards`, when given, places the standards there instead (x along the bench from its middle): a bench
## whose sitting places are disclosed puts them where its sitters' feet do not go. `armrests`, when given, lists
## the standards (x) that carry an armrest and a back post, where its sitters' hands do not go; otherwise every
## standard does.
## `setback` moves the back and its posts that much further back (metres; [method bench_layout]: behind the sitters'
## measured trunk), and `fronts` (standard x -> metres forward of the seat's middle) ends a standard's iron leg there
## instead of under the seat's front ([method bench_layout]: clear of the sitters' measured legs). `posts`, when given,
## lists the standards (x) that carry a back post ([method bench_layout]: where the sitters' hands do not go behind
## the back); otherwise the armrest standards do. A back post is an iron upright from the floor to the top slat, in
## the slats' own plane and lean ([method bench_post_span]), so the back stands on it. `seat_front`, when less than
## half the seat's depth, ends the seat that far forward of its middle ([method bench_layout]: behind where the
## sitters' shins come up under it); the slats share what is left, and the legs end under it.
static func bench_row(parent: Node3D, length: float, depth: float, seat_h: float, style: Dictionary,
		standards: Array = [], armrests: Variant = null, setback := 0.0, fronts: Dictionary = {},
		posts: Variant = null, seat_front := INF) -> Node3D:
	var n := _root(parent, "bench_row")
	var seat_z := -depth * 0.5 + SEAT_DEPTH * 0.5 + 0.02
	var ahead := minf(SEAT_DEPTH * 0.5, seat_front)
	var seat_d := SEAT_DEPTH * 0.5 + ahead
	for k in 3:
		var slat_z := seat_z + SEAT_DEPTH * 0.5 - seat_d * (k + 0.5) / 3.0
		Build.box(n, Vector3(0, seat_h - 0.02, slat_z), Vector3(length - 0.06, SEAT_SLAB, seat_d / 3.0 - 0.012),
			style["wood"])
	var back_z := seat_z + SEAT_DEPTH * 0.5 + BACK_GAP + setback
	for k in 3:
		var y := seat_h + BACK_FIRST + k * BACK_PITCH
		Build.box(n, Vector3(0, y, back_z + k * BACK_LEAN), Vector3(length - 0.06, BACK_SLAT.x, BACK_SLAT.y), style["wood"])
	var xs: Array = standards.duplicate()
	if xs.is_empty():
		var count := maxi(2, int(ceil(length / STANDARD_PITCH)) + 1)
		for i in count:
			xs.append(-length * 0.5 + END_INSET + (length - 2.0 * END_INSET) * float(i) / float(count - 1))
	var arms: Array = xs if armrests == null else armrests
	var uprights: Array = arms if posts == null else posts
	var leg := bench_leg_span()
	# the legs end under a shortened seat as under the full one: as far in from its front edge
	leg.y = minf(leg.y, ahead - (SEAT_DEPTH * 0.5 - leg.y))
	# the back post: the slats' centre line (z = back_z at the first slat, leaning back BACK_LEAN per BACK_PITCH)
	# carried from the floor to the top slat's top, the slats' own thickness deep
	var lean := atan(BACK_LEAN / BACK_PITCH)
	var y0 := seat_h + BACK_FIRST
	var top := y0 + 2.0 * BACK_PITCH + BACK_SLAT.x * 0.5
	for x in xs:
		var front := clampf(float(fronts.get(x, leg.y)), leg.x, leg.y)
		# the piece's front is -Z: forward of the seat's middle by f is z = seat_z - f; no room, no leg
		if front > leg.x:
			Build.box(n, Vector3(x, (seat_h - 0.04) * 0.5, seat_z - (front + leg.x) * 0.5),
				Vector3(STANDARD_W, seat_h - 0.04, front - leg.x), style["metal"])
		if uprights.has(x):
			var post := Build.box(n, Vector3.ZERO, Vector3(STANDARD_W, top / cos(lean), BACK_SLAT.y), style["metal"])
			post.transform = Transform3D(Basis(Vector3.RIGHT, lean),
				Vector3(x, top * 0.5, back_z + (top * 0.5 - y0) * tan(lean)))
		if arms.has(x):
			Build.box(n, Vector3(x, seat_h + 0.22, seat_z), Vector3(ARMREST_W, 0.04, SEAT_DEPTH), style["metal"])
	n.set_meta("seat_h", seat_h)
	return n


## Where a bench row's parts stand, front to back, as seen by a sitter whose pelvis is over the seat's middle:
## metres forward of it (+ toward the front edge) -- the iron leg under the seat, and the armrest over it together
## with the back post behind the back ([method bench_row]'s own geometry).
static func bench_leg_span() -> Vector2:
	return Vector2(-(SEAT_DEPTH - 0.04) * 0.5, (SEAT_DEPTH - 0.04) * 0.5)


static func bench_arm_span() -> Vector2:
	return Vector2(-(SEAT_DEPTH * 0.5 + 0.03 + STANDARD_W * 0.5), SEAT_DEPTH * 0.5)


## Where a back post stands front to back above the seat, for a back set back `setback` ([method bench_row]'s own
## geometry): metres forward of the seat's middle (negative: behind it), from its rear face at the top slat's top to
## its front face at the seat. It is in the slats' plane, so its front face is never ahead of theirs.
static func bench_post_span(setback: float) -> Vector2:
	var tilt := BACK_LEAN / BACK_PITCH
	var behind := SEAT_DEPTH * 0.5 + BACK_GAP + setback
	return Vector2(-(behind + BACK_SLAT.y * 0.5 + (2.0 * BACK_PITCH + BACK_SLAT.x * 0.5) * tilt),
		-(behind - BACK_SLAT.y * 0.5 - BACK_FIRST * tilt))


## Where the recorded sitting clips put the hands and the feet round a seat `seat_h` high (`sit_zones.json`, the
## measured seat height nearest it; the seated loop, PR S34-f D-s4-2), as far as they reach where each part of a bench
## row stands: {arm, leg} metres to either side of the pelvis point -- the hands' over the armrest's and back post's
## span front to back ([method bench_arm_span]), the feet's over the leg's ([method bench_leg_span]) -- or {} when not
## measured.
const ZONES := "res://assets/characters/sit_zones.json"


static func bench_zones(seat_h: float) -> Dictionary:
	var doc: Variant = JSON.parse_string(FileAccess.get_file_as_string(ZONES)) if FileAccess.file_exists(ZONES) else null
	if typeof(doc) != TYPE_DICTIONARY or typeof(doc.get("seats")) != TYPE_ARRAY or float(doc.get("band_m", 0.0)) <= 0.0:
		return {}
	var best: Dictionary = {}
	for s: Dictionary in doc["seats"]:
		if best.is_empty() or absf(float(s["height_m"]) - seat_h) < absf(float(best["height_m"]) - seat_h):
			best = s
	if best.is_empty() or not best.has("arm_lateral_by_forward_m") or not best.has("leg_lateral_by_forward_m"):
		return {}
	var band := float(doc["band_m"])
	# the played clips' trunk and legs (D-s6-1): a back's setback, a standard's front; {} where not measured
	return {"arm": _reach_over(best["arm_lateral_by_forward_m"], band, bench_arm_span()),
		"leg": _reach_over(best["leg_lateral_by_forward_m"], band, bench_leg_span()), "band": band,
		"arm_bands": best["arm_lateral_by_forward_m"],
		"trunk": best.get("trunk_back_by_height_m", {}), "played": best.get("leg_played_lateral_by_forward_m", {}),
		"front": best.get("leg_front_by_drop_m", {})}


## The back's slats as a sitter whose pelvis is over the seat's middle meets them: [low, high] metres over the seat,
## and how far behind the pelvis point the slat's front face stands ([method bench_row]'s own geometry, no setback).
static func bench_back_faces() -> Array:
	var out: Array = []
	for k in 3:
		var y := BACK_FIRST + k * BACK_PITCH
		out.append([y - BACK_SLAT.x * 0.5, y + BACK_SLAT.x * 0.5,
			SEAT_DEPTH * 0.5 + BACK_GAP + k * BACK_LEAN - BACK_SLAT.y * 0.5])
	return out


## How far a bench's back stands further back so that every slat's face is behind the sitters' trunk (PR S34-f, D-s6-1,
## strict reading: the backrest is an allowed contact surface bound by `item.overlap.parts`): over the bands of `trunk`
## (`sit_zones.json` `trunk_back_by_height_m`: height over the seat -> metres behind the pelvis point, the played
## clips' farthest, `band` wide) that overlap a slat's height, the most the trunk reaches past the slat's face; 0 when
## the trunk stays in front of every slat, or the zone is not measured. No number is typed: the zone is measured, the
## faces are the piece's own.
static func bench_back_setback(trunk: Dictionary, band: float) -> float:
	var most := 0.0
	for f: Array in bench_back_faces():
		for edge: String in trunk:
			var e := float(edge)
			if e < float(f[1]) and e + band > float(f[0]):
				most = maxf(most, float(trunk[edge]) - float(f[2]))
	return most


## How far forward of the seat's middle a bench row's seat may reach (coordinator decision (b), 2026-12-01): over the
## bands of `front` (`sit_zones.json` `leg_front_by_drop_m`: band near edge, metres below the seat top -> the nearest
## any shin, foot or toe vertex of the played clips comes forward of the pelvis point, `band` deep) that overlap the
## seat slats' own thickness, the nearest; INF where none is measured (the seat keeps its depth). No number is
## typed: the zone is measured, the slab is the piece's own.
static func bench_seat_front(front: Dictionary, band: float) -> float:
	var least := INF
	for edge: String in front:
		var e := float(edge)
		if e < 0.0 and e + band > -SEAT_SLAB:
			least = minf(least, float(front[edge]))
	return least


## Where a standard `room` metres clear of its nearest sitter's middle (less half the standard's width) ends its iron
## leg, metres forward of the seat's middle (PR S34-f, D-s6-1: the end standards from the played legs' zone): the leg
## runs from the back of the seat forward over every band of `played` (`leg_played_lateral_by_forward_m`, forward band
## near edge -> metres to either side, `band` wide) where the sitters' shins and feet stay within `room`, and stops at
## the first band, going forward, where they reach past it. The seat's whole span ([method bench_leg_span]) when they
## never do; its back edge (no leg) when they do already there.
static func bench_leg_front(played: Dictionary, band: float, room: float) -> float:
	var span := bench_leg_span()
	var front := span.y
	for edge: String in played:
		var e := float(edge)
		if e < span.y and e + band > span.x and float(played[edge]) > room:
			front = minf(front, maxf(e, span.x))
	return front


## The farthest to either side over the bands (near edge -> metres, `band` wide) that overlap `span` (forward, m).
static func _reach_over(bands: Dictionary, band: float, span: Vector2) -> float:
	var most := 0.0
	for edge: String in bands:
		var e := float(edge)
		if e < span.y and e + band > span.x:
			most = maxf(most, float(bands[edge]))
	return most


## A bench row's standards and armrests for sitters at `along` (their pelvis points, x along the piece from its
## middle), the piece `length` long: {standards, arms, clear, fallback}. The candidates are the piece's end positions
## ([constant END_INSET] in from its ends) and the points halfway between neighbouring sitters; a candidate is a
## standard where it is clear of every sitter's feet zone (`zones`, [method bench_zones]) by half the standard's width,
## and carries an armrest where it is clear of every sitter's hands zone by half the armrest's width. Where no
## candidate is clear of the feet zone, or the zones are not measured, the bench stands on its two end standards with
## no armrest (coordinator decision 2026-11-30, D-s4-2 (b); `fallback` true): the no-clipping gate over the played
## clips (PR S34-f §5.7 item 4) then judges what the sitters' feet meet. `clear`: the least margin the zone-placed
## parts leave (metres; INF when none was placed by the zones), negative when the zones are not measured.
##
## The played clips' zones (D-s6-1, strict reading) then set the back's `setback` ([method bench_back_setback]) and, per
## standard, where its leg ends (`fronts`: x -> metres forward of the seat's middle, [method bench_leg_front]); `legless`
## lists a standard whose leg the played legs leave no room for anywhere under the seat (none drawn there).
static func bench_layout(length: float, along: Array, zones: Dictionary) -> Dictionary:
	var lay := _bench_parts(length, along, zones)
	lay["setback"] = 0.0
	lay["fronts"] = {}
	lay["legless"] = []
	lay["seat_front"] = INF
	# unmeasured: a back post on every standard, as on a bench row with no disclosed sitters
	lay["posts"] = (lay["standards"] as Array).duplicate()
	if zones.is_empty():
		return lay
	var band := float(zones.get("band", 0.0))
	lay["setback"] = bench_back_setback(zones.get("trunk", {}), band)
	lay["seat_front"] = bench_seat_front(zones.get("front", {}), band)
	# the back posts (coordinator decision 4, 2026-12-01: the back visibly supported, nothing in the hand, arm or trunk
	# zones): on every standard where the sitters' hands, as far as they reach over the post's span behind the back
	# ([method bench_post_span]), leave half the post's width; the trunk stays in front of the slats ([method
	# bench_back_setback]), and the post is in their plane
	var hands := _reach_over(zones.get("arm_bands", {}), band, bench_post_span(float(lay["setback"])))
	lay["posts"] = []
	for x: float in lay["standards"]:
		var gap := INF
		for p: float in along:
			gap = minf(gap, absf(x - float(p)))
		var room := gap - hands - STANDARD_W * 0.5
		if room >= 0.0:
			lay["posts"].append(x)
			lay["clear"] = minf(float(lay["clear"]), room)
	var played: Dictionary = zones.get("played", {})
	if played.is_empty() or along.is_empty():
		return lay
	for x: float in lay["standards"]:
		var gap := INF
		for p: float in along:
			gap = minf(gap, absf(x - float(p)))
		var front := bench_leg_front(played, band, gap - STANDARD_W * 0.5)
		lay["fronts"][x] = front
		if front <= bench_leg_span().x:
			lay["legless"].append(x)
	return lay


static func _bench_parts(length: float, along: Array, zones: Dictionary) -> Dictionary:
	var ends: Array = [-length * 0.5 + END_INSET, length * 0.5 - END_INSET]
	if zones.is_empty():
		return {"standards": ends, "arms": [], "clear": -1.0, "fallback": true}
	var sitters := along.duplicate()
	sitters.sort()
	var cands: Array = [ends[0]]
	for k in range(1, sitters.size()):
		cands.append((float(sitters[k - 1]) + float(sitters[k])) * 0.5)
	cands.append(ends[1])
	var standards: Array = []
	var arms: Array = []
	var clear := INF
	for x: float in cands:
		var gap := INF
		for p: float in sitters:
			gap = minf(gap, absf(x - p))
		var leg_room := gap - float(zones["leg"]) - STANDARD_W * 0.5
		if leg_room < 0.0:
			continue
		standards.append(x)
		clear = minf(clear, leg_room)
		var arm_room := gap - float(zones["arm"]) - ARMREST_W * 0.5
		if arm_room >= 0.0:
			arms.append(x)
			clear = minf(clear, arm_room)
	if standards.is_empty():
		return {"standards": ends, "arms": [], "clear": INF, "fallback": true}
	return {"standards": standards, "arms": arms, "clear": clear, "fallback": false}


# --- kiosk -----------------------------------------------------------------------------------------

## A timber news kiosk `size.x` x `size.y`, `height` tall, its counter at the front: a panelled body to
## the counter, corner posts, a roof with a shallow awning, and a roll shutter over the front opening.
## Shut: the shutter is down. Open: it is up, papers on the counter and a rack of them inside.
static func kiosk(parent: Node3D, size: Vector2, height: float, style: Dictionary) -> Node3D:
	var n := _root(parent, "kiosk", "kiosk")
	var w := size.x
	var d := size.y
	var counter := 1.05
	var roof_y := height - 0.25
	Build.box(n, Vector3(0, counter * 0.5, 0), Vector3(w - 0.04, counter, d - 0.04), style["wood"])
	Build.box(n, Vector3(0, counter + 0.02, -0.02), Vector3(w, 0.04, d), style["accent"])
	for sx: float in [-1.0, 1.0]:
		for sz: float in [-1.0, 1.0]:
			Build.box(n, Vector3(sx * (w * 0.5 - 0.05), height * 0.5, sz * (d * 0.5 - 0.05)),
				Vector3(0.10, height, 0.10), style["wood"])
	# the back and sides above the counter, closed
	Build.box(n, Vector3(0, (counter + roof_y) * 0.5, d * 0.5 - 0.03), Vector3(w - 0.1, roof_y - counter, 0.04),
		style["wood"])
	for sx: float in [-1.0, 1.0]:
		Build.box(n, Vector3(sx * (w * 0.5 - 0.03), (counter + roof_y) * 0.5, 0), Vector3(0.04, roof_y - counter, d - 0.1),
			style["wood"])
	Build.box(n, Vector3(0, roof_y + 0.12, -0.10), Vector3(w + 0.30, 0.24, d + 0.50), style["accent"])
	var shut := Node3D.new()
	shut.name = "Shut"
	n.add_child(shut)
	live_box(shut, Vector3(0, (counter + roof_y) * 0.5, -d * 0.5 + 0.03), Vector3(w - 0.12, roof_y - counter, 0.03),
		style["plaster"])
	var open := Node3D.new()
	open.name = "Open"
	n.add_child(open)
	live_box(open, Vector3(0, roof_y - 0.10, -d * 0.5 + 0.03), Vector3(w - 0.12, 0.20, 0.06), style["plaster"])
	for i in 4:
		var x := -w * 0.3 + w * 0.2 * i
		live_box(open, Vector3(x, counter + 0.06 + 0.01 * (i % 2), -d * 0.5 + 0.18), Vector3(0.30, 0.04 + 0.02 * (i % 2), 0.22),
			Mats.paint(Color(0.90, 0.88, 0.80), 0.9))
	for k in 3:
		live_box(open, Vector3(0, counter + 0.35 + k * 0.30, d * 0.5 - 0.12), Vector3(w - 0.4, 0.22, 0.06),
			Mats.paint(Color(0.84, 0.80, 0.70), 0.9))
	return n


# --- ticket window bay -------------------------------------------------------------------------------

## A ticket counter `width` wide at `counter_h`, `counter_depth` deep, and a carved timber screen above
## it to `screen_h` with `grilles` brass grilles. Behind each grille a shutter; the plate under the
## middle reads `sign.window_closed` when shut. Open, the shutters are up -- and no clerk is drawn: a
## clerk is a disclosed person, drawn by the cast binding (S26).
static func window_bay(parent: Node3D, width: float, counter_h: float, counter_depth: float, screen_h: float,
		grilles: int, style: Dictionary) -> Node3D:
	var n := _root(parent, "ticket_window", "window")
	Build.box(n, Vector3(0, counter_h * 0.5, 0), Vector3(width, counter_h, counter_depth), style["wood"])
	Build.box(n, Vector3(0, counter_h + 0.025, -0.02), Vector3(width + 0.04, 0.05, counter_depth + 0.06),
		style["accent"])
	var z := counter_depth * 0.5 - 0.06
	var top := counter_h + 0.05
	var pitch := width / float(grilles)
	var shut := Node3D.new()
	shut.name = "Shut"
	n.add_child(shut)
	var open := Node3D.new()
	open.name = "Open"
	n.add_child(open)
	# the screen: a head over the openings, the piers between them, a sill under them
	Build.box(n, Vector3(0, (top + OPENING.y + 0.15 + screen_h) * 0.5, z),
		Vector3(width, screen_h - top - OPENING.y - 0.15, 0.10), style["wood"])
	Build.box(n, Vector3(0, top + 0.075, z), Vector3(width, 0.15, 0.10), style["wood"])
	var edge := -width * 0.5
	for i in grilles + 1:
		var stop := (-width * 0.5 + pitch * (i + 0.5) - OPENING.x * 0.5) if i < grilles else width * 0.5
		Build.box(n, Vector3((edge + stop) * 0.5, top + 0.15 + OPENING.y * 0.5, z),
			Vector3(stop - edge, OPENING.y, 0.10), style["wood"])
		edge = stop + OPENING.x
	for i in grilles:
		var cx := -width * 0.5 + pitch * (i + 0.5)
		var sill := top + 0.15
		for b in 7:
			var bx := cx - OPENING.x * 0.5 + OPENING.x * (b + 0.5) / 7.0
			Build.box(n, Vector3(bx, sill + OPENING.y * 0.5, z - 0.03), Vector3(0.012, OPENING.y, 0.012), style["metal"])
		Build.box(n, Vector3(cx, sill + OPENING.y * 0.62, z - 0.03), Vector3(OPENING.x, 0.015, 0.015), style["metal"])
		live_box(shut, Vector3(cx, sill + OPENING.y * 0.5, z + 0.04), Vector3(OPENING.x, OPENING.y, 0.02),
			style["accent"])
		live_box(open, Vector3(cx, sill + OPENING.y + 0.03, z + 0.04), Vector3(OPENING.x, 0.06, 0.02), style["accent"])
	# the plate, on the screen's sill under the middle of the openings
	live_box(shut, Vector3(0, top + 0.075, z - 0.06), Vector3(0.70, 0.13, 0.01), style["dark"])
	var plate := Build.label(shut, Vector3(0, top + 0.075, z - 0.07), "", 0.09, Color(0.94, 0.88, 0.70), PI, 48)
	plate.name = "Plate"
	plate.set_meta("text_key", "sign.window_closed")
	return n


# --- departures board --------------------------------------------------------------------------------

## A framed board `width` x `height`, its centre at the origin, its face toward -Z: the heading
## `sign.departures` and, below a rule, a body that reads `sign.no_service`, or one row per disclosed line.
## A text too large for its part of the board is written smaller (`_fit`), never over the other.
static func board(parent: Node3D, width: float, height: float, style: Dictionary) -> Node3D:
	var n := _root(parent, "departures_board", "board")
	n.set_meta("mw_face_m", Vector2(width, height))
	var rule := height * 0.5 - HEAD_M * 1.6
	Build.box(n, Vector3(0, 0, 0.04), Vector3(width + 0.16, height + 0.16, 0.06), style["wood"])
	Build.box(n, Vector3(0, 0, 0.0), Vector3(width, height, 0.03), style["dark"])
	Build.box(n, Vector3(0, rule, -0.018), Vector3(width * 0.9, 0.012, 0.004), style["metal"])
	var head := Build.label(n, Vector3(0, height * 0.5 - HEAD_M * 0.9, -0.02), "", HEAD_M, Color(0.96, 0.86, 0.56), PI, 64)
	head.name = "Heading"
	head.set_meta("text_key", "sign.departures")
	head.set_meta("mw_room", [Vector2(width * 0.9, height * 0.5 - rule), HEAD_M])
	# the body has the board below the rule to itself
	var body := Build.label(n, Vector3(0, (rule - height * 0.5) * 0.5, -0.02), "", BODY_M, Color(0.92, 0.92, 0.88), PI, 64)
	body.name = "Body"
	body.set_meta("mw_room", [Vector2(width * 0.9, rule + height * 0.5), BODY_M])
	return n


# --- clock -------------------------------------------------------------------------------------------

## A round wall clock of `diameter`, its centre at the origin, its face toward -Z: a bronze rim, a
## white face with twelve marks and, when the world keeps a calendar, two hands.
static func clock(parent: Node3D, diameter: float, style: Dictionary) -> Node3D:
	var n := _root(parent, "clock", "clock")
	var r := diameter * 0.5
	var face := Build.cyl(n, Vector3.ZERO, r, r, 0.04, Mats.paint(Color(0.94, 0.92, 0.86), 0.5), 32)
	face.transform = Transform3D(Basis(Vector3.RIGHT, PI * 0.5), Vector3(0, 0, 0))
	var rim := Build.cyl(n, Vector3.ZERO, r + 0.04, r + 0.04, 0.03, style["metal"], 32)
	rim.transform = Transform3D(Basis(Vector3.RIGHT, PI * 0.5), Vector3(0, 0, 0.012))
	for k in 12:
		var a := TAU * k / 12.0
		var mark := Build.box(n, Vector3(sin(a) * r * 0.84, cos(a) * r * 0.84, -0.025), Vector3(0.018, r * 0.12, 0.005),
			style["dark"])
		mark.basis = Basis(Vector3.BACK, -a)
	var hands := Node3D.new()
	hands.name = "Hands"
	n.add_child(hands)
	for spec: Array in [["Hour", r * 0.50, 0.035], ["Minute", r * 0.78, 0.022]]:
		var pivot := Node3D.new()
		pivot.name = spec[0]
		pivot.position = Vector3(0, 0, -0.035)
		hands.add_child(pivot)
		live_box(pivot, Vector3(0, spec[1] * 0.5 - 0.02, 0), Vector3(spec[2], spec[1], 0.006), style["dark"])
	return n


# --- the fixtures' state -----------------------------------------------------------------------------

## Shows `state` (MineWorldStationState's dictionary plus `clock`, seconds into the day or -1) on a
## fixture built here. A node with no `mw_fixture` is left alone.
static func show(n: Node3D, state: Dictionary) -> void:
	var kind := String(n.get_meta("mw_fixture", ""))
	match kind:
		"kiosk", "window":
			var open := String(state.get(kind, MineWorldStationState.SHUT)) == MineWorldStationState.OPEN
			(n.get_node("Open") as Node3D).visible = open
			(n.get_node("Shut") as Node3D).visible = not open
		"board":
			(n.get_node("Body") as Label3D).text = board_text(state.get("board", {}))
		"clock":
			var t := int(state.get("clock", MineWorldStationClock.NO_HANDS))
			var hands := n.get_node("Hands") as Node3D
			hands.visible = t >= 0
			if t >= 0:
				# seen from the front (-Z), a positive turn about +Z is clockwise
				(hands.get_node("Hour") as Node3D).basis = Basis(Vector3.BACK, TAU * float(t % 43200) / 43200.0)
				(hands.get_node("Minute") as Node3D).basis = Basis(Vector3.BACK, TAU * float(t % 3600) / 3600.0)
	for label in n.find_children("*", "Label3D", true, false):
		if label.has_meta("text_key"):
			(label as Label3D).text = MineWorldText.text(String(label.get_meta("text_key")))
		if label.has_meta("mw_room"):
			_fit(label as Label3D, label.get_meta("mw_room")[0], label.get_meta("mw_room")[1])


## Sets `label`'s letters `size_m` high, or as much smaller as its text needs to fit in `room` (metres).
static func _fit(label: Label3D, room: Vector2, size_m: float) -> void:
	var font := label.font if label.font != null else ThemeDB.fallback_font
	var px := font.get_multiline_string_size(label.text, HORIZONTAL_ALIGNMENT_CENTER, -1, label.font_size)
	label.pixel_size = minf(size_m / label.font_size, minf(room.x / maxf(px.x, 1.0), room.y / maxf(px.y, 1.0)))


## The board's body: the catalog's `sign.no_service`, or one row per disclosed line with its next
## times (`{line, next: [world seconds]}`, the provisional shape of Q-S29e-3).
static func board_text(b: Variant) -> String:
	if typeof(b) != TYPE_DICTIONARY or String(b.get("state", "")) != MineWorldStationState.LINES:
		return MineWorldText.text("sign.no_service")
	var rows := PackedStringArray()
	for line in b.get("lines", []):
		if typeof(line) != TYPE_DICTIONARY:
			continue
		var name: Variant = line.get("line", "")
		var label := String(name.get("entity", "")) if typeof(name) == TYPE_DICTIONARY else str(name)
		var times := PackedStringArray()
		for t in line.get("next", []):
			times.append(MineWorldClockFormat.day_time(int(t)))
		rows.append("%s   %s" % [label, "  ".join(times)])
	return MineWorldText.text("sign.no_service") if rows.is_empty() else "\n".join(rows)
