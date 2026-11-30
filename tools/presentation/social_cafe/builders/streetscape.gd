## Street furniture, planting and people.
##
## `VISUAL_SLICE.md` sec.4 lists the minimum: lamps, a kerbside edge treatment,
## a bench, a litter bin, A-boards, planters, the cafe's own outdoor seating,
## street trees, planting with real foliage, a climbing or trailing plant, and
## at least two other figures. All of it is here, and the density is set from
## `05_main_street_golden_hour` and `01_lakeside_promenade` rather than from a
## feeling about how much is enough -- both plates are crowded with small
## objects along the kerb line, and an empty pavement is the clearest single
## tell that a street was modelled rather than observed.
extends RefCounted

const SliceStreet := preload("street.gd")
const Profile := preload("profile.gd")

const WALK := SliceStreet.WALK_Y
## The planted bank's west face at the street's east end (`SliceStreet.build`'s
## bank box spans X_MAX - 1 .. X_MAX + 11), and how far onto it a bank tree that
## drew west of it is set back (QE-2).
const BANK_WEST := SliceStreet.X_MAX - 1.0
const BANK_SET_BACK := 0.5


## `with_people` false builds every piece of the streetscape except its
## decorative townspeople: a connected client draws only the world's people
## (step-15 D-16c-6; "One world, two views" rule 1). Decided before anything is
## built, so nothing is hidden afterwards.
## `west_open`: a station closes the west end (S29-d), so the street runs on over its forecourt and the
## west end's air walls are not built.
static func build(parent: Node3D, with_people := true, west_open := false) -> Node3D:
	var g := Node3D.new()
	g.name = "Streetscape"
	parent.add_child(g)

	_lamps(g)
	_kerbline(g)
	_trees(g)
	var terrace := _cafe_terrace(g)
	_planting(g)
	_air_walls(g, west_open)
	_seating_and_bins(g)
	_signs(g)
	_bicycle(g, Vector3(12.4, WALK, -7.05), -0.22)
	if with_people:
		_people(g, terrace[1])
	return g


# --- lighting the street -------------------------------------------------------

## Cast-iron columns with a hooded head, lit. `05` is a golden-hour plate and
## its lamps are on: a lamp that is visibly a lamp and visibly off reads as a
## prop, and the warm pool under it is one of the few things in the frame that
## is not the sun.
static func _lamps(g: Node3D) -> void:
	for x in [-24.0, -8.0, 9.0, 25.0]:
		_lamp(g, Vector3(x, WALK, -4.30), true)
	for x in [-17.0, 1.0, 18.0]:
		_lamp(g, Vector3(x, WALK, 4.30), false)


static func _lamp(g: Node3D, pos: Vector3, banner: bool) -> void:
	var n := Props.place(g, "street_lamp_01", pos, 0.0, Color(0.44, 0.45, 0.46))
	var box := SliceProps.aabb_of(n)
	var h := box.size.y
	Build.blocker(g, pos, 0.13, 2.4)
	var head := pos + Vector3(0, h * 0.94, 0)
	var l := OmniLight3D.new()
	l.light_color = Color(1.0, 0.80, 0.54)
	l.light_energy = 3.4
	l.omni_range = 9.0
	l.omni_attenuation = 1.3
	l.shadow_enabled = false
	l.position = head
	g.add_child(l)
	Build.sphere(g, head, 0.085, Mats.emissive(Color(1.0, 0.86, 0.62), 6.0), 8)
	if not banner:
		return
	# the banner `05` hangs from its columns, printed both sides
	var iron := SlicePalette.iron()
	for sy in [2.72, 3.94]:
		Build.box(g, pos + Vector3(0.26, sy, 0), Vector3(0.52, 0.045, 0.045), iron)
	var bx := pos + Vector3(0.50, 3.33, 0)
	Build.box(g, bx, Vector3(0.02, 1.16, 0.62),
		SlicePalette.canvas(Color(0.286, 0.336, 0.404)))
	for sz in [1.0, -1.0]:
		Profile.text(g, bx + Vector3(sz * 0.016, 0.0, 0.0),
			"A KINDER\nBRIGHTER\nMINEWORLD", 0.072, Color(0.90, 0.90, 0.88),
			SlicePalette.serif_font(), (PI * 0.5 if sz > 0.0 else -PI * 0.5))


# --- the kerb line -------------------------------------------------------------

## Bollards and a litter bin along the kerb. `05` has fluted cast-iron bollards
## between the paving and the carriageway, and they are the object that most
## establishes the kerb as an edge rather than a texture change.
static func _kerbline(g: Node3D) -> void:
	var iron := SlicePalette.iron(0.48)
	var x := -2.0
	while x < 21.0:
		_bollard(g, Vector3(x, WALK, -3.92), iron)
		x += 2.35
	for bx in [-19.0, -16.6, 7.6]:
		_bollard(g, Vector3(bx, WALK, 3.92), iron)
	_litter_bin(g, Vector3(3.6, WALK, -4.05))
	_litter_bin(g, Vector3(-21.4, WALK, -4.05))


static func _bollard(g: Node3D, pos: Vector3, iron: Material) -> void:
	Build.cyl(g, pos, 0.105, 0.125, 0.78, iron, 12)
	Build.cyl(g, pos + Vector3(0, 0.78, 0), 0.085, 0.115, 0.10, iron, 12)
	Build.sphere(g, pos + Vector3(0, 0.90, 0), 0.085, iron, 10)
	Build.cyl(g, pos, 0.145, 0.160, 0.09, iron, 12)
	Build.blocker(g, pos, 0.16, 1.0)


static func _litter_bin(g: Node3D, pos: Vector3) -> void:
	var iron := SlicePalette.iron(0.54)
	Build.cyl(g, pos + Vector3(0, 0.16, 0), 0.21, 0.185, 0.60, iron, 14)
	Build.cyl(g, pos + Vector3(0, 0.76, 0), 0.235, 0.235, 0.05, iron, 14)
	Build.cyl(g, pos, 0.06, 0.06, 0.18, iron, 8)
	Build.cyl(g, pos, 0.14, 0.16, 0.05, iron, 10)
	Build.blocker(g, pos, 0.24, 0.9)


# --- vegetation ----------------------------------------------------------------

static func _trees(g: Node3D) -> void:
	# North pavement, clear of the cafe frontage so the shopfront stays readable
	var north := [-27.5, -20.5, -12.5, 20.5, 27.0]
	for i in range(north.size()):
		_street_tree(g, Vector3(north[i], WALK, -4.95), 7.4 + (i % 3) * 0.5, 3100 + i * 71)
	var south := [-29.0, -22.0, -13.0, -5.0, 3.5, 12.0, 21.0]
	for i in range(south.size()):
		_street_tree(g, Vector3(south[i], WALK, 4.95), 7.0 + (i % 4) * 0.6, 5200 + i * 53)
	# the planted bank closing the east end
	var rng := RandomNumberGenerator.new()
	rng.seed = 9001
	for i in range(22):
		var p := Vector3(rng.randf_range(30.0, 44.0), 1.8,
			rng.randf_range(-17.0, 2.0))
		if p.z > -2.0:
			p.y = 1.1
		# THE PRUNE (S15 PR 12e, step-11 §22 QE-2, FU-12d-1). One of these trees drew
		# west of the bank, over the north pavement: its trunk's collider hung 1.66 m
		# above the walking surface, a branch at head height that stopped a 3D player
		# where the server has no solid. Real pavements keep branches at least 2.44 m
		# (8 ft) above the walkway (San Mateo, CA, code 27.84.040; Kaukauna, WI;
		# Custer, SD; Bartlesville, OK). It is set back onto the bank it belongs to;
		# its random draws are unchanged, so every other tree stands where it stood.
		if p.x < BANK_WEST and p.z > SliceStreet.NORTH_FACE:
			p.x = BANK_WEST + BANK_SET_BACK
		Props.broadleaf(g, p, rng.randf_range(6.5, 10.5), 6100 + i * 37)
	for i in range(16):
		Props.conifer(g, Vector3(rng.randf_range(32.0, 50.0), 1.8,
			rng.randf_range(-26.0, -12.0)), rng.randf_range(8.0, 13.0), 7100 + i * 29)


## A street tree standing in a square tree pit with an iron grille, which is how
## both plates plant them -- a trunk rising straight out of paving reads wrong.
static func _street_tree(g: Node3D, pos: Vector3, h: float, seed_v: int) -> void:
	Build.box(g, Vector3(pos.x, WALK - 0.03, pos.z), Vector3(1.35, 0.06, 1.35),
		Mats.paint(Color(0.140, 0.112, 0.090), 0.98))
	var iron := SlicePalette.iron(0.55)
	for i in range(7):
		var f := -0.58 + i * 0.19
		Build.box(g, Vector3(pos.x + f, WALK + 0.005, pos.z), Vector3(0.05, 0.04, 1.32), iron)
		Build.box(g, Vector3(pos.x, WALK + 0.005, pos.z + f), Vector3(1.32, 0.04, 0.05), iron)
	Build.box(g, Vector3(pos.x, WALK - 0.02, pos.z), Vector3(1.50, 0.10, 1.50),
		SlicePalette.kerbstone())
	Props.broadleaf(g, pos, h, seed_v)
	# a tree guard: three hoops on four stakes
	for i in range(4):
		var a := TAU * float(i) / 4.0 + 0.4
		Build.cyl(g, pos + Vector3(cos(a) * 0.36, 0, sin(a) * 0.36), 0.022, 0.022, 1.35,
			iron, 6)


## Where the world's street floor ends but the scene runs on -- the carriageway
## at both ends and the pavements' last metres by the bank and the west end --
## hidden walls stand just outside the edge, so the body stops where the world's
## does: the world's street is x -34 .. 34 between the frontages (S15 PR 12e,
## §22.15 X12e-23; "a far field, air walls allowed"). Nothing drawn changes.
const AIR_T := 0.20
const AIR_H := 3.0


static func _air_walls(g: Node3D, west_open := false) -> void:
	var x0 := SliceStreet.X_MIN
	var x1 := SliceStreet.X_MAX
	var n := SliceStreet.NORTH_FACE
	var s := SliceStreet.SOUTH_FACE
	for wall in [
			# the carriageway's ends
			[Vector3(x0 - AIR_T * 0.5, 0, 0.0), Vector3(AIR_T, AIR_H, 7.50)],
			[Vector3(x1 + AIR_T * 0.5, 0, -2.10), Vector3(AIR_T, AIR_H, 2.10)],
			# the south pavement's ends, and the north pavement's by the bank
			[Vector3(x0 + 1.0, 0, s + AIR_T * 0.5), Vector3(2.0, AIR_H, AIR_T)],
			[Vector3(x1 - 1.55, 0, s + AIR_T * 0.5), Vector3(3.10, AIR_H, AIR_T)],
			[Vector3(x1 - 2.75, 0, n - AIR_T * 0.5), Vector3(3.60, AIR_H, AIR_T)]]:
		var at: Vector3 = wall[0]
		if west_open and at.x < x0:      # the carriageway's west end opens onto the forecourt
			continue
		Build.box_blocker(g, Vector3(at.x, WALK + AIR_H * 0.5, at.z), wall[1])


static func _planting(g: Node3D) -> void:
	# Stone planters along the kerb, deep enough to be furniture. The north row
	# stands at -4.62, 0.20 m back from the bollard line: at -4.42 the planters at
	# 0.4 and 14.6 stood over the bollards at 0.35 and 14.45, a drawn bollard's base
	# 0.185 m inside the planter's lip (S36-P5a, ARC-332; street.yaml moved with it)
	for x in [-6.2, 0.4, 14.6, 22.2]:
		_stone_planter(g, Vector3(x, WALK, -4.62), 1.55, 0.95)
	for x in [-24.5, -10.0, 6.5]:
		_stone_planter(g, Vector3(x, WALK, 4.42), 1.35, 0.90)
	# the cafe's own pots, either side of its door
	# 10.75, was 11.10: the florist's door (x 11.33-12.35) opens now, and the
	# planter stood 0.22 m across its approach
	for p in [Vector3(1.05, WALK, -7.35), Vector3(10.75, WALK, -7.35)]:
		# one shrub out of the file's four, by name -- see dressing.gd -- planted in the box's soil,
		# heaped 20 mm over the rim as a box in bloom is filled: lower, the shrub's spreading base
		# ran 24 mm through the box's walls (S36-P5c, scratch nightly 39540403533)
		var planted := SliceProps.potted(g, "planter_box_01", p, 0.2, Color(0.96, 0.94, 0.90),
			"shrub_02", 0.7, Color(0.90, 1.00, 0.84), ["_d"], true, false, -0.02)
		var box: Node3D = planted[0]
		var shrub: Node3D = planted[1]
		# the shrub spills 0.35 m past the box on every side, and a body meets it: the box's
		# solid in street.yaml is the box and the shrub's drawn footprint, and so is this (S36-P5c)
		var held := SliceProps.true_box(box).merge(SliceProps.true_box(shrub))
		Build.box_blocker(g, held.get_center(), held.size)
		# 03's planter box is in flower and spills over its front edge; a box of
		# shrub alone read as a hedge
		Props.flowerbed(g, p + Vector3(0, 0.42, 0), 0.80, 0.32, int(p.x * 97.0) + 11)
		for k in range(3):
			Build.card(g, p + Vector3(-0.30 + k * 0.30, 0.30, 0.24), 0.30, 0.42,
				Mats.card(ProcGen.leaf_card(int(p.x * 13.0) + k, Color(0.286, 0.430, 0.184)), 0.9),
				0.0, 0.0, false)
	# Flanking the door, never in it: the door opening is x 2.96..3.94, and the
	# first version stood a pot at x 3.55, which the drive found as the thing
	# the body stopped against 1.3 m short of the threshold.
	for p in [Vector3(2.30, WALK, -7.62), Vector3(4.62, WALK, -7.62),
			Vector3(8.70, WALK, -7.25)]:
		SliceProps.potted(g, "planter_pot_clay", p, -0.4, Color(0.94, 0.90, 0.86), "shrub_03", 1.4,
			Color(0.92, 1.00, 0.86), ["_a"], true)


## shrub_02 `_b`'s turn that lays its long side along a planter: its footprint is then 1.37 m by
## 0.84 m (the planters are 1.35-1.55 m by 0.90-0.95 m).
const STONE_SHRUB_YAW := 2.53

static func _stone_planter(g: Node3D, pos: Vector3, w: float, d: float) -> void:
	var stone := SlicePalette.kerbstone()
	Build.box(g, Vector3(pos.x, WALK + 0.30, pos.z), Vector3(w, 0.60, d), stone, 0.0, true)
	Build.box(g, Vector3(pos.x, WALK + 0.63, pos.z), Vector3(w + 0.10, 0.07, d + 0.10), stone)
	Build.box(g, Vector3(pos.x, WALK + 0.58, pos.z), Vector3(w - 0.16, 0.06, d - 0.16),
		Mats.paint(Color(0.130, 0.100, 0.076), 0.98))
	var seed_v := int(absf(pos.x) * 131.0) + 7
	Props.flowerbed(g, Vector3(pos.x, WALK + 0.70, pos.z), w - 0.22, d - 0.22, seed_v)
	Props.grass_patch(g, Vector3(pos.x, WALK + 0.62, pos.z), w - 0.26, d - 0.26,
		seed_v + 3, 4.0)
	# centred by its true footprint and turned with its long side along the planter: off centre by
	# w x 0.22 and at 0.9 rad it spilled 0.21-0.38 m past the planter's solid (S36-P5c)
	SliceProps.put(g, "shrub_02", Vector3(pos.x, WALK + 0.62, pos.z), STONE_SHRUB_YAW,
		Color(0.88, 0.98, 0.82), 0.28, 0.86, ["_b"], true)


# --- the cafe's pavement, and other seating ------------------------------------

## `03` puts three bistro tables under the window with timber-slat chairs on
## black metal frames, a potted plant on one table, and the A-board beside them.
## Returns the three placed sets, west to east, so a seated figure can be put on
## one of their chairs rather than at a coordinate of its own.
static func _cafe_terrace(g: Node3D) -> Array[Node3D]:
	var warm := Color(1.04, 0.96, 0.86)
	var sets: Array[Node3D] = []
	for i in range(3):
		var x := 4.60 + i * 2.05
		sets.append(Props.place(g, "outdoor_table_chair_set_01", Vector3(x, WALK, -6.30),
			1.55 + i * 0.22, warm))
		# The world holds each set as two crossed boxes, 1.24 m by 0.806 m
		# (worlds/social-cafe/places/street.yaml; `bodies` has no round solid), so
		# the hidden collider is those boxes, not a 0.62 m cylinder that left the
		# boxes' corners free (S15 PR 12e, §22.15 X12e-23)
		# the east-west box widened to hold the set's two chairs, which stand east and west of the
		# table, by their drawn footprints: street.yaml holds the same box (S36-P5c)
		var held := AABB(Vector3(x - 0.62, WALK, -6.30 - 0.403), Vector3(1.24, 0.85, 0.806))
		for chair in ["outdoor_table_chair_set_01_chair_01", "outdoor_table_chair_set_01_chair_02"]:
			held = held.merge(SliceProps.true_box(sets[i], sets[i].find_child(chair, true, false) as Node3D))
		Build.box_blocker(g, held.get_center(), held.size)
		Build.box_blocker(g, Vector3(x, WALK + 0.425, -6.30), Vector3(0.806, 0.85, 1.24))
	# a small potted plant on the first table, and a cup on its saucer on the third, each at the
	# drawn table top's middle (read from the set's own mesh, as `_chair_seat` does): typed at
	# 5.72 and 7.80 they stood between two tables, on a chair (S36-P5c)
	var first := _table_top(sets[0])
	SliceProps.put(g, "calathea_orbifolia_01", first, 0.4, Color(0.92, 1.02, 0.88), 0.28, 0.86, ["_b"])
	var third := _table_top(sets[2]) + Vector3(0.12, 0.0, 0.04)
	SliceProps.put(g, "tea_set_01", third, 1.1, Color.WHITE, 0.28, 0.86, ["_saucer_circular_03"])
	SliceProps.put(g, "tea_set_01", third + Vector3(0, 0.016, 0), 1.7, Color.WHITE, 0.28, 0.86,
		["_cup_small_01"])
	# the A-boards
	var board := SliceProps.put_solid(g, "standing_chalkboard_01", Vector3(2.35, WALK, -6.55), 0.55,
		Color(0.92, 0.90, 0.86))
	# street.yaml holds this board by its whole drawn footprint (S36-P5c); so does its collider
	var held := SliceProps.true_box(board)
	Build.box_blocker(g, held.get_center(), held.size)
	SliceProps.put_solid(g, "standing_chalkboard_01", Vector3(-27.2, WALK, -6.30), -0.42,
		Color(0.92, 0.90, 0.86))
	return sets


## Where a person sits on one chair of a placed table set, in `g`'s frame: on the
## chair's seat, facing the table. Read from the set's own meshes, because the
## asset's chairs sit at its origin with their geometry offset inside the mesh --
## a coordinate typed beside the set is a guess about the asset. (The figure was
## once typed at the set's own coordinate, which is the table's middle, and sat
## inside the table top: the operator's 2026-10-06 review.)
static func _chair_seat(set: Node3D, chair: String) -> Transform3D:
	var c := _part_bounds(set, chair).get_center()
	var t := _part_bounds(set, "outdoor_table_chair_set_01_table").get_center()
	var to_table := Vector3(t.x - c.x, 0.0, t.z - c.z).normalized()
	# the bounds include the chair's back, so the seat's middle is a little nearer
	# the table than the bounds' middle
	var seat := Vector3(c.x, WALK, c.z) + to_table * 0.06
	# a body faces +z at yaw 0
	return Transform3D(Basis(Vector3.UP, atan2(to_table.x, to_table.z)), seat)


## The middle of a placed set's drawn table top, in `g`'s frame.
static func _table_top(set: Node3D) -> Vector3:
	var t := SliceProps.true_box(set, set.find_child("outdoor_table_chair_set_01_table", true, false)
		as Node3D)
	return Vector3(t.get_center().x, t.end.y, t.get_center().z)


## A named mesh of a placed asset, as bounds in the asset's parent's frame.
static func _part_bounds(set: Node3D, part: String) -> AABB:
	var mi := set.find_child(part, true, false) as MeshInstance3D
	assert(mi != null, "no part %s in %s" % [part, set.name])
	var xf := set.transform
	var n: Node = mi
	var chain: Array[Transform3D] = []
	while n != set:
		chain.push_front((n as Node3D).transform)
		n = n.get_parent()
	for x in chain:
		xf = xf * x
	return xf * mi.get_aabb()


## The street's benches are drawn from the world's own bench definition (PR S34-f C6, coordinator decision
## 2026-11-30): the bench's solid box and the sit points along it, as disclosed in
## `worlds/social-cafe/places/street.yaml` (Market Town shares the file), street millimetres:
## [min x, min y, max x, max y, height], the facing of the bench's three sit points and their `at`s
## (`sit-points`, 600 mm apart, 260 mm in front of the box; S34-c). The drawn bench is the station's furnishing
## piece (`StationPieces.bench_row`: slatted seat, back, iron standards) built to the solid's length and depth,
## its back on the side its sit points face away from, its seat at BENCH_SEAT_M. The collider is the solid.
## Its standards and armrests (coordinator decisions D-s4-2, 2026-11-30) stand where the sitters' hands and feet
## do not go: of the piece's own end positions and the points halfway between neighbouring sitters, a standard (the
## iron leg) only where every sitter's feet zone leaves room for it, and an armrest and back post on it only where
## every sitter's hands zone does -- the zones the recorded seated loop is measured to hold on every body at this
## seat height (`sit_zones.json`, `cast.py sit-gates --zones --write`; [method _layout]); where no standard is clear,
## the two end standards and no armrest (D-s4-2 (b)). No position is typed.
const BENCHES := [
	[[-19400, -150, -17500, 550, 840], 180000, [[-19050, -410], [-18450, -410], [-17850, -410]]],
	[[-7400, -10350, -5500, -9650, 840], 0, [[-7050, -9390], [-6450, -9390], [-5850, -9390]]],
]
## 0.45 m: within VISUAL_SLICE sec.3.4 (0.42-0.47 m) and the 2010 ADA Standards sec.903.5 (bench seat
## 17-19 in, 430-485 mm above the finish floor), as `sit_points/lakeside.yaml` cites.
const BENCH_SEAT_M := 0.45
## Where the street place's (0, 0) stands in the scene; `source.gd`'s FRAME_ORIGIN is this one.
const FRAME_ORIGIN := Vector3(3.45, 0.0, -4.90)


static func _seating_and_bins(g: Node3D) -> void:
	for b: Array in BENCHES:
		var box: Array = b[0]
		var lo := MineWorldSpace.to_3d({"x": box[0], "y": box[1]})
		var hi := MineWorldSpace.to_3d({"x": box[2], "y": box[3]})
		var c := FRAME_ORIGIN + (lo + hi) * 0.5
		var size := Vector3(absf(hi.x - lo.x), float(box[4]) / 1000.0, absf(hi.z - lo.z))
		# the piece faces -Z at yaw 0 (its back on +Z), as `furnishings.yaml`'s `bench.station` (front_md 0)
		var yaw := deg_to_rad(-float(b[1]) / 1000.0)
		var along_x := absf(sin(yaw)) < 0.7
		var length := size.x if along_x else size.z
		var depth := size.z if along_x else size.x
		var basis := Basis(Vector3.UP, yaw)
		var lay := _layout(b)
		var n := StationPieces.bench_row(g, length, depth, BENCH_SEAT_M, StationPieces.style_of("timber"),
			lay["standards"], lay["arms"])
		n.transform = Transform3D(basis, Vector3(c.x, WALK, c.z))
		Build.box_blocker(g, Vector3(c.x, WALK + size.y * 0.5, c.z), size)


## Where the recorded sitting clips put the hands and the feet round a seat BENCH_SEAT_M high (`sit_zones.json`, the
## measured seat height nearest it), as far as they reach where each part of the bench stands: {arm, leg} metres to
## either side of the pelvis point -- the hands' over the armrest's and back post's span front to back
## (`StationPieces.bench_arm_span`), the feet's over the leg's (`bench_leg_span`), the pelvis over the seat's middle
## (the depiction's anchor) -- or {} when not measured.
const ZONES := "res://assets/characters/sit_zones.json"


static func _zones() -> Dictionary:
	var doc: Variant = JSON.parse_string(FileAccess.get_file_as_string(ZONES))
	if typeof(doc) != TYPE_DICTIONARY or typeof(doc.get("seats")) != TYPE_ARRAY or float(doc.get("band_m", 0.0)) <= 0.0:
		return {}
	var best: Dictionary = {}
	for s: Dictionary in doc["seats"]:
		if best.is_empty() or absf(float(s["height_m"]) - BENCH_SEAT_M) < absf(float(best["height_m"]) - BENCH_SEAT_M):
			best = s
	if best.is_empty() or not best.has("arm_lateral_by_forward_m") or not best.has("leg_lateral_by_forward_m"):
		return {}
	var band := float(doc["band_m"])
	return {"arm": _reach_over(best["arm_lateral_by_forward_m"], band, StationPieces.bench_arm_span()),
		"leg": _reach_over(best["leg_lateral_by_forward_m"], band, StationPieces.bench_leg_span())}


## The farthest to either side over the bands (near edge -> metres, `band` wide) that overlap `span` (forward, m).
static func _reach_over(bands: Dictionary, band: float, span: Vector2) -> float:
	var most := 0.0
	for edge: String in bands:
		var e := float(edge)
		if e < span.y and e + band > span.x:
			most = maxf(most, float(bands[edge]))
	return most


## One street bench's standards and armrests ([constant BENCHES] row `b`), x along the piece from its middle:
## {standards, arms, clear, fallback}. The candidates are the piece's end positions (`StationPieces.END_INSET` in from
## its ends) and the points halfway between neighbouring sitters (their `at`s along the bench); a candidate is a
## standard where it is clear of every sitter's feet zone by half the standard's width, and carries an armrest where
## it is clear of every sitter's hands zone by half the armrest's width. Where no candidate is clear of the feet zone,
## the bench stands on its two end standards with no armrest (coordinator decision 2026-11-30, D-s4-2 (b);
## `fallback` true): the no-clipping gate over the played clips (S34-f §5.7 item 4) then judges what the sitters'
## feet meet. `clear`: the least margin the zone-placed parts leave (metres; INF when none was placed by the zones),
## negative only when the zones are not measured -- the export's SCALE row refuses that.
static func _layout(b: Array) -> Dictionary:
	var box: Array = b[0]
	var lo := MineWorldSpace.to_3d({"x": box[0], "y": box[1]})
	var hi := MineWorldSpace.to_3d({"x": box[2], "y": box[3]})
	var c := FRAME_ORIGIN + (lo + hi) * 0.5
	var yaw := deg_to_rad(-float(b[1]) / 1000.0)
	var along_x := absf(sin(yaw)) < 0.7
	var length := absf(hi.x - lo.x) if along_x else absf(hi.z - lo.z)
	var basis := Basis(Vector3.UP, yaw)
	var along: Array = []
	for p: Array in b[2]:
		var at := FRAME_ORIGIN + MineWorldSpace.to_3d({"x": p[0], "y": p[1]})
		along.append((at - c).dot(basis.x))
	along.sort()
	var ends: Array = [-length * 0.5 + StationPieces.END_INSET, length * 0.5 - StationPieces.END_INSET]
	var cands: Array = [ends[0]]
	for k in range(1, along.size()):
		cands.append((float(along[k - 1]) + float(along[k])) * 0.5)
	cands.append(ends[1])
	var z := _zones()
	if z.is_empty():
		return {"standards": ends, "arms": [], "clear": -1.0, "fallback": true}
	var standards: Array = []
	var arms: Array = []
	var clear := INF
	for x: float in cands:
		var gap := INF
		for p: float in along:
			gap = minf(gap, absf(x - p))
		var leg_room := gap - float(z["leg"]) - StationPieces.STANDARD_W * 0.5
		if leg_room < 0.0:
			continue
		standards.append(x)
		clear = minf(clear, leg_room)
		var arm_room := gap - float(z["arm"]) - StationPieces.ARMREST_W * 0.5
		if arm_room >= 0.0:
			arms.append(x)
			clear = minf(clear, arm_room)
	if standards.is_empty():
		return {"standards": ends, "arms": [], "clear": INF, "fallback": true}
	return {"standards": standards, "arms": arms, "clear": clear, "fallback": false}


## The least room any street bench's zone-placed standards and armrests leave the sitters' zones (metres; [method
## _layout]): the export's SCALE row, which refuses unmeasured zones. A bench on its end standards (D-s4-2 (b)) adds
## nothing here; it is printed, and item 4 judges it.
static func bench_clearance() -> float:
	var least := INF
	for b: Array in BENCHES:
		var lay := _layout(b)
		if lay["fallback"]:
			print("streetscape: a street bench stands on its end standards %s with no armrest: no standard position is clear of the sitters' measured feet zone (D-s4-2 (b))" % [lay["standards"]])
		least = minf(least, float(lay["clear"]))
	return least


## The fingerpost from `01` and `02`, and the street-name plate from `05`.
static func _signs(g: Node3D) -> void:
	var post := Vector3(-0.9, WALK, -4.45)
	var timber := SlicePalette.painted(Color(0.316, 0.236, 0.164), 0.80)
	Build.box(g, post + Vector3(0, 1.30, 0), Vector3(0.14, 2.60, 0.14), timber)
	Build.prism(g, post + Vector3(0, 2.68, 0), Vector3(0.20, 0.16, 0.20), timber)
	Build.blocker(g, post, 0.14, 2.2)
	var labels := ["Lakeside", "Town Square", "Market", "Trails"]
	for i in range(labels.size()):
		var y := 2.36 - i * 0.30
		var dir := 1.0 if i % 2 == 0 else -1.0
		var c := post + Vector3(dir * 0.52, y, 0.0)
		Build.box(g, c, Vector3(0.92, 0.22, 0.035), timber)
		Build.prism(g, c + Vector3(dir * 0.53, 0, 0), Vector3(0.22, 0.22, 0.035), timber,
			(PI * 0.5 if dir > 0.0 else -PI * 0.5))
		for sz in [1.0, -1.0]:
			Profile.text(g, c + Vector3(0, 0, sz * 0.026), labels[i], 0.082,
				Color(0.94, 0.92, 0.88), SlicePalette.serif_font(),
				0.0 if sz > 0.0 else PI)


## A bicycle leaning against the kerb, as `05` has at its right edge. Built from
## primitives: no CC0 library in `DEP-8`'s approved set ships one.
static func _bicycle(g: Node3D, pos: Vector3, yaw: float) -> void:
	var n := Node3D.new()
	n.transform = Transform3D(Basis(Vector3.UP, yaw) * Basis(Vector3.FORWARD, 0.20), pos)
	g.add_child(n)
	var tyre := Mats.paint(Color(0.075, 0.075, 0.078), 0.82)
	var frame := Mats.paint(Color(0.176, 0.212, 0.240), 0.34, 0.55)
	var steel := Mats.paint(Color(0.62, 0.63, 0.62), 0.28, 0.85)
	for sx in [-0.54, 0.54]:
		# Rings, not discs. The tyre and the rim were two solid filled discs,
		# 0.345 and 0.30 m, which hid the spokes entirely: the wheels read as
		# black toy discs (operator review, 10_second_building_door.jpg).
		var c := Vector3(sx, 0.345, 0)
		_ring(n, c, 0.345, 0.312, tyre)
		_ring(n, c, 0.312, 0.296, steel)
		for i in range(12):
			var a := TAU * float(i) / 12.0
			var s := Build.cyl(n, Vector3.ZERO, 0.0035, 0.0035, 0.60, steel, 4)
			s.transform = Transform3D(Basis(Vector3.FORWARD, a), c)
		Profile.disc(n, c, 0.035, 0.07, steel, 10)   # the hub
	for seg in [[Vector3(-0.54, 0.345, 0), Vector3(-0.06, 0.74, 0)],
			[Vector3(-0.06, 0.74, 0), Vector3(0.36, 0.98, 0)],
			[Vector3(-0.06, 0.74, 0), Vector3(0.10, 0.31, 0)],
			[Vector3(0.10, 0.31, 0), Vector3(-0.54, 0.345, 0)],
			[Vector3(0.10, 0.31, 0), Vector3(0.36, 0.98, 0)],
			[Vector3(0.36, 0.98, 0), Vector3(0.54, 0.345, 0)]]:
		var a: Vector3 = seg[0]
		var b: Vector3 = seg[1]
		var mi := Build.cyl(n, Vector3.ZERO, 0.019, 0.019, a.distance_to(b), frame, 7)
		# local frame: look_at_from_position would read these as global
		# positions and draw the frame on the road at the world origin
		mi.transform = Transform3D(Basis.looking_at(b - a, Vector3.UP), (a + b) * 0.5)
		mi.rotate_object_local(Vector3.RIGHT, PI * 0.5)
	Build.box(n, Vector3(-0.06, 0.80, 0), Vector3(0.22, 0.05, 0.10), tyre)     # saddle
	Build.box(n, Vector3(0.40, 1.02, 0), Vector3(0.05, 0.05, 0.44), frame)     # bars
	Build.blocker(g, pos, 0.5, 1.1)


## An open ring in the bicycle's wheel plane (local x-y), centred on `c`.
static func _ring(n: Node3D, c: Vector3, r_out: float, r_in: float, mat: Material) -> void:
	var t := TorusMesh.new()
	t.outer_radius = r_out
	t.inner_radius = r_in
	t.rings = 40
	t.ring_segments = 8
	var mi := MeshInstance3D.new()
	mi.mesh = t
	mi.material_override = mat
	# TorusMesh lies in x-z, round y; a quarter turn about x stands it upright
	mi.transform = Transform3D(Basis(Vector3.RIGHT, PI * 0.5), c)
	n.add_child(mi)


## Two figures on the pavement, so the street is inhabited. Static, deliberately:
## a walking crowd is a simulation question and this slice is a presentation one.
static func _people(g: Node3D, terrace_set: Node3D) -> void:
	var rng := RandomNumberGenerator.new()
	rng.seed = 40711
	var a := NPC.make(rng, NPC.Pose.STAND, 1.74, false)
	a.transform = Transform3D(Basis(Vector3.UP, 2.1), Vector3(-9.4, WALK, -5.60))
	g.add_child(a)
	var b := NPC.make(rng, NPC.Pose.STAND, 1.68, false)
	b.transform = Transform3D(Basis(Vector3.UP, -0.6), Vector3(-8.5, WALK, -5.95))
	g.add_child(b)
	var c := NPC.make(rng, NPC.Pose.SIT, 1.72, false)
	# on the east chair of the middle terrace table, facing it
	c.transform = _chair_seat(terrace_set, "outdoor_table_chair_set_01_chair_01")
	g.add_child(c)
	var d := NPC.make(rng, NPC.Pose.STAND, 1.76, false)
	d.transform = Transform3D(Basis(Vector3.UP, 1.3), Vector3(19.8, WALK, 5.2))
	g.add_child(d)
