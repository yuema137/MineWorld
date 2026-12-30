## Where each of the world's places sits in this scene -- learned from the
## server, never listed here (step-15 §20, D-16c-2, D-16c-3).
##
## The world frame is fixed (+x east, +y north, `CORE_CONCEPTS.md` §6.1), so a
## binding only translates. What the scene asserts about a world is its
## depiction's entries (`SliceDepiction.depictions()`, ARC-144): which drawn room,
## door or street depicts a place with which TAGS. Everything else follows from
## what the server discloses (16c's D-16c-3 rule, generalised by S33-c §5.2):
##
##   candidates   an entry is a candidate for a place when all its tags are
##                among the place's disclosed tags; the one with the most tags
##                wins, and a tie is a miss, never a guess
##   the anchor   the first observed place with a candidate that can anchor: an
##                entry with a declared frame origin anchors at it; an entry with
##                a door puts the place's one passage `here` on the door's
##                in-point and its `there` -- the place it leads to -- on the
##                door's out-point. That place is drawn as the STREET entry.
##                A seat that starts in the STREET entry's place anchors the
##                same way from the street side: through its first passage
##                whose door sign (`to_tags`, `ARC-82`) names a drawn door's
##                entry (`_bind_street_anchor`).
##   the street   an entry with a declared frame puts the street there, at the height of the lowest sill of the drawn doors
##                ([method _street_at]), whichever place is seen first and whichever doorway leads to it (#1199). So
##                every place lies where it lies in every game.
##   the rest     standing in a bound place, every passage it discloses binds
##                the place it leads to by DOORWAY COINCIDENCE: the drawn door
##                whose out-point lies within DOOR_MATCH of the doorway's scene
##                point. An enterable door binds its room's volume to that place
##                (the florist becomes the world's store, SC-3); a closed door
##                binds the place as a shell behind it (next rule). When
##                the place's tags are known, a door an entry claims binds only a
##                place that entry is a candidate for.
##   a closed     a closed door has nothing drawn behind it, so the place behind it
##   door         binds as a SHELL with its doorway on the door's in-point, exactly
##                as an enterable door's room: origin = in_point(door) - there
##                (3D-UP R-1). `SliceShellDoors` makes that door passable.
##
## A doorway that lands on no drawn door binds its place as a SHELL (16f-b,
## `ARC-52`): by translation only, one wall beyond the floor it is reached from
## (`DoorwayGap`, #1026), and drawn from its own disclosure (`SliceShells`) once it
## is stood in. Its own floor's edge is known only then, so its frame is set once
## more at that moment and never again (`_settle`). A world whose depiction draws
## no entry at all (`SlicePlainDepiction`) anchors its first place at the scene's
## origin as a SHELL, and every other place follows by the same gluing. A doorway
## that lands on a drawn door already bound, or on one an entry claims for other
## tags, is still a miss (`misses`): the probe names it. Nothing is fitted,
## widened or guessed (R-16c-1). No place key is named here.
##
## The drawn doors are the depiction's (`SliceDepiction.doors()`, the scene's one
## registry `SliceDoors.rows`), filled by the code that builds each door:
## [sill centre (global), façade yaw, label, the room's place volume ("" for a
## closed door), the depth from the sill to the room's inner face, the room
## floor's height above the sill] (D-16c-4).
##
## Presentation only: this decides where things are DRAWN. Which place the body
## is in is still the server's answer; the client reports the body in the place
## whose volume it stands in, and the movement system decides the crossing.
class_name SliceLayout
extends RefCounted

## How each bound place is drawn (the SHOWN report's `drawn_as`, D-16c-7).
const ROOM := "room"
const DOOR := "door"
const STREET := "street"
## A place no depiction entry draws: one wall beyond its doorway (`DoorwayGap`) and
## drawn plainly from its disclosed `place-shape` by `SliceShells` (16f-b,
## `ARC-52`).
const SHELL := "shell"

## The authoring rule 12d adopted for every doorway (step-11 SD-D3): a doorway
## point stands 0.40 m in front of its door, on each side. A door's out-point
## is its sill plus this along the façade's outward normal; its in-point is the
## sill minus (the depth to the room's inner face + this). The client's art
## convention matching the world's, checked end to end by `--layout` (L-1).
const DOOR_INSET := 0.40
## How far, horizontally, a disclosed doorway's scene point may lie from a drawn
## door's out-point and still be that door (D-16c-5): under the narrowest drawn
## door's clearance either side of a body, and the tolerance the project uses
## for scene-against-world geometry. Never widened after a measurement.
const DOOR_MATCH := 0.15
## Two sides of a doorway this near to opposite are in line: disclosed lengths are whole millimetres.
const IN_LINE := 0.001

## place id -> its passages as the world disclosed them where the observer
## stood: [{ "to": id, "here": {x, y}, "there": {x, y} }], exactly as received
var passages := {}
## place id -> its tags as the world listed them where the observer stood
var tags := {}
## place id -> where its frame's (0, 0) lands in this scene, at its floor
var origins := {}
## place id -> ROOM | DOOR | STREET, for every bound place
var drawn_as := {}
## place id -> the scene volume that depicts it ("" for a door)
var volumes := {}
## place id -> the index in `SliceDoors.rows` of the door bound to it
var doors := {}
## place id -> why a doorway to it bound nothing:
## { "at": scene point, "nearest": label, "distance": metres, "why": text }
var misses := {}
## place id -> the floor and solids the world disclosed for it (`place-shape`), once it was stood in
var shapes := {}
## "<from>><to>" -> { from, to, distance (metres), why }: the doorways whose two sides do not lie opposite each other in
## the scene. A place keeps the frame it was first drawn in, so a second way into it may be out of line.
var askew := {}
## place id -> [the place it was reached from, the passage]: bound, its own floor not disclosed yet.
var _unsettled := {}
## The place stood in before this one: the way a new place is walked into.
var _stood := ""
## The place that anchored the scene (in Social Café, the café room's), once
## the observer has stood in it.
var anchor := ""
## The place drawn as the depiction's street.
var street := ""
## What this scene draws: the run's depiction (`SliceWorlds.current`).
var depiction: SliceDepiction = SliceWorlds.current
## "<from>><to>" -> true: doorways the harness flag `--drop-doorway` left out of the scene (PR 16e,
## Q-PAR-3). Never set on the play path.
var _hidden_doorways := {}


## Learn from one observation of the observer's own place: its tags and
## passages, then whatever binding they make possible.
func learn(obs: MineWorldObservation) -> void:
	var place := obs.place()
	if place == "":
		return
	var t: Variant = obs.entity(place).get("tags", [])
	tags[place] = (t as Array).duplicate() if typeof(t) == TYPE_ARRAY else []
	passages[place] = _passages_of(obs, place)
	var shape: Variant = obs.component_value(place, "place-shape")
	if typeof(shape) == TYPE_DICTIONARY and (shape.get("floor", {}) as Dictionary).has_all(["min", "max"]):
		shapes[place] = shape
	if anchor == "":
		_bind_anchor(place, typeof(shape) == TYPE_DICTIONARY)
	_settle(place)
	_stood = place
	if anchor != "" and origins.has(place):
		_bind_doorways(place)
		_note_askew(place)


## The tags of the entries that can anchor the scene, as one line (`--layout`'s text).
func anchor_tags() -> String:
	var out := PackedStringArray()
	for e in _entries():
		if e["origin"] != null or (e["door"] >= 0 and e["drawn_as"] != STREET):
			out.append(",".join(e["tags"]))
	return " / ".join(out)


## Whether people in `place` can be drawn: its frame is bound to the scene.
func is_drawn(place: String) -> bool:
	return origins.has(place)


## The place a scene volume depicts, or "" if it depicts none yet.
func place_of_volume(volume: String) -> String:
	if volume == "":
		return ""
	for p in volumes:
		if volumes[p] == volume:
			return p
	return ""


## World millimetres in a bound place's frame -> a point in this scene.
func to_scene(place: String, local: Variant) -> Vector3:
	var p := MineWorldSpace.to_3d(local)
	return (origins.get(place, Vector3.ZERO) as Vector3) + Vector3(p.x, 0.0, p.z)


## A point in this scene -> world millimetres in a bound place's frame. Height
## is never reported (`SliceLink.REPORT_HEIGHT`).
func to_world(place: String, p: Vector3) -> Dictionary:
	var rel := p - (origins.get(place, Vector3.ZERO) as Vector3)
	rel.y = 0.0
	return MineWorldSpace.from_3d(rel)


## A point in this scene -> metres (east, north) in a bound place's frame.
func to_metres(place: String, p: Vector3) -> Vector2:
	var rel := p - (origins.get(place, Vector3.ZERO) as Vector3)
	return Vector2(rel.x, -rel.z)


## The drawn door bound to `place`, as the registry holds it ([sill, yaw, …]), or [] when the place is bound
## to no drawn door (S31-e: a shop's price board stands above it; nothing is guessed, R-16c-1).
func door_of(place: String) -> Array:
	var at: int = doors.get(place, -1)
	var drawn := _doors()
	return drawn[at] if at >= 0 and at < drawn.size() else []


## A drawn door's out-point: on the street side, DOOR_INSET in front of its sill.
static func out_point(door: Array) -> Vector3:
	return (door[0] as Vector3) + _outward(door) * DOOR_INSET


## A drawn door's in-point: inside its room, DOOR_INSET past the inner face, at
## the room's floor.
static func in_point(door: Array) -> Vector3:
	var depth: float = door[4] if door.size() > 4 else 0.0
	var floor_h: float = door[5] if door.size() > 5 else 0.0
	return (door[0] as Vector3) - _outward(door) * (depth + DOOR_INSET) + Vector3(0.0, floor_h, 0.0)


## The façade's outward normal: its local +z (toward the street), turned by its yaw.
static func _outward(door: Array) -> Vector3:
	var yaw: float = door[1]
	return Vector3(sin(yaw), 0.0, cos(yaw))


## What the scene shows of the world, in S12 13a's `SHOWN` keys and meanings
## (D-16c-7): every bound place; every passage of every place the observer
## stood in whose two sides are both bound, exactly as disclosed; and `people`,
## already read back from the DRAWN positions by the caller -- [{ id, label,
## at: scene point }] -- each turned into `local` in the observer's place
## frame. What is not drawn is not reported.
func shown(here: String, people: Array) -> Dictionary:
	var places := []
	for p in drawn_as:
		places.append({"place": p, "drawn_as": drawn_as[p], "tags": tags.get(p, [])})
	var doorways := []
	for from in passages:
		if not drawn_as.has(from):
			continue
		for p in passages[from]:
			if not drawn_as.has(p["to"]) or _hidden_doorways.has("%s>%s" % [from, p["to"]]):
				continue
			doorways.append({"from": from, "to": p["to"],
				"here": [int(p["here"].get("x", 0)), int(p["here"].get("y", 0))],
				"there": [int(p["there"].get("x", 0)), int(p["there"].get("y", 0))]})
	var shown_people := []
	for who in people:
		var local := to_world(here, who["at"]) if is_drawn(here) else {}
		shown_people.append({"id": who["id"], "label": who["label"],
			"local": null if local.is_empty() else local})
	return {"place": here, "places": places, "doorways": doorways, "people": shown_people}


## Harness only (`--drop-doorway=<from>,<to>`, PR 16e Q-PAR-3): the doorway from `from` to `to` is no
## longer bound in this scene, so the report leaves it out, as it would a doorway the scene never drew.
func hide_doorway(from: String, to: String) -> void:
	_hidden_doorways["%s>%s" % [from, to]] = true


## Whether the world disclosed a doorway from `from` to `to` where the observer stood.
func knows_doorway(from: String, to: String) -> bool:
	for p in passages.get(from, []):
		if p["to"] == to:
			return true
	return false


## The doorways of `place` that open into a gap of one wall: every one with a place drawn from its disclosure on either
## side and no drawn door in it. [] while the shape of `place` is not known.
func gaps(place: String) -> Array[DoorwayGap]:
	var out: Array[DoorwayGap] = []
	for p in passages.get(place, []) if shapes.has(place) and origins.has(place) else []:
		var to: String = p["to"]
		if origins.has(to) and SHELL in [drawn_as[place], drawn_as[to]] and not _by_door(place, p):
			out.append(DoorwayGap.of(shapes[place], p, shapes.get(to, {})))
	return out


## Whether both sides of doorway `g` of `place` lie opposite each other in the scene, so that a body can walk through.
## A place nobody has stood in yet will lie opposite the doorway it is entered by.
func in_line(place: String, g: DoorwayGap) -> bool:
	return _unsettled.has(g.to) or (g.faces() and _off(place, g) <= IN_LINE)


## How far the place behind `g` lies from where this doorway would put it, metres.
func _off(place: String, g: DoorwayGap) -> float:
	return _horizontal(origins[g.to], (origins[place] as Vector3) + _across(g.origin()))


# --- binding ------------------------------------------------------------------------

## The passages disclosed on `place`, the well-formed ones, as received.
static func _passages_of(obs: MineWorldObservation, place: String) -> Array:
	var out := []
	var leads: Variant = obs.component(place, "passages").get("leads_to", [])
	if typeof(leads) != TYPE_ARRAY:
		return out
	for p in leads:
		if typeof(p) != TYPE_DICTIONARY or typeof(p.get("to")) != TYPE_DICTIONARY \
				or typeof(p.get("here")) != TYPE_DICTIONARY or typeof(p.get("there")) != TYPE_DICTIONARY:
			continue
		var to := String(p["to"].get("entity", ""))
		if to != "":
			# A doorway discloses the tags of the place it leads to (`ARC-82`): the door sign.
			var to_tags: Variant = p.get("to_tags", [])
			out.append({"to": to, "here": p["here"], "there": p["there"],
				"to_tags": (to_tags as Array).duplicate() if typeof(to_tags) == TYPE_ARRAY else []})
	return out


func _entries() -> Array:
	return depiction.depictions() if depiction != null else []


func _doors() -> Array:
	return depiction.doors() if depiction != null else SliceDoors.rows


## The index of the entry that depicts a place with `place_tags`, or -1: every
## entry whose tags are all among them is a candidate, the most tags wins, and a
## tie is reported through `why` (rule 1, never a guess).
func _candidate(place_tags: Array, why: Array = []) -> int:
	var best := -1
	var best_n := -1
	var tied := PackedStringArray()
	var entries := _entries()
	for i in entries.size():
		var t: PackedStringArray = entries[i]["tags"]
		if t.is_empty():
			continue
		var all := true
		for x in t:
			all = all and place_tags.has(x)
		if not all:
			continue
		if t.size() > best_n:
			best_n = t.size()
			best = i
			tied = PackedStringArray([",".join(t)])
		elif t.size() == best_n:
			tied.append(",".join(t))
	if tied.size() > 1:
		why.append("ambiguous: entries %s" % " and ".join(tied))
		return -1
	return best


## The first place with a candidate that can anchor binds the scene (rule 2), and
## the place its door opens onto is the street (rule 3). A depiction with no
## entries (a world drawn plainly from disclosure) anchors the first place at the
## scene's origin, drawn as a SHELL. A first place no entry is a candidate for binds by
## R-2 (`_bind_unanchored`) when it disclosed its shape (`shaped`).
func _bind_anchor(place: String, shaped := false) -> void:
	if depiction != null and _entries().is_empty():
		anchor = place
		_bind(place, SHELL, "", -1, Vector3.ZERO)
		return
	var why := []
	var c := _candidate(tags[place], why)
	if c < 0:
		if not why.is_empty():
			misses[place] = {"at": Vector3.ZERO, "nearest": "", "distance": INF, "why": why[0]}
		elif shaped:
			_bind_unanchored(place)
		return
	var e: Dictionary = _entries()[c]
	if e["origin"] != null:
		anchor = place
		if e["drawn_as"] == STREET:
			street = place
		_bind(place, e["drawn_as"], e["volume"], e["door"], _street_at(e) if e["drawn_as"] == STREET else e["origin"])
		return
	if e["drawn_as"] == STREET:
		_bind_street_anchor(place, c)
		return
	if e["door"] < 0:
		return
	var ps: Array = passages[place]
	if ps.size() > 1:
		# 3D-UP T-4: a room with several doorways (a station's hall) anchors through the one whose door sign
		# (`to_tags`, `ARC-82`) names the street, the side its drawn door opens onto; none or several is a miss
		ps = ps.filter(func(q: Dictionary) -> bool:
			var s := _candidate(q["to_tags"])
			return s >= 0 and _entries()[s]["drawn_as"] == STREET)
	if ps.size() != 1:
		misses[place] = {"at": Vector3.ZERO, "nearest": "", "distance": INF,
			"why": "the anchor discloses %d passages to a street; its drawn room has one door" % ps.size()}
		return
	var d: Array = _doors()[e["door"]]
	var p: Dictionary = ps[0]
	anchor = place
	_bind(place, e["drawn_as"], e["volume"], e["door"], in_point(d) - _flat(p["here"]))
	# its door need not open onto the street: a platform's opens onto the station's hall, by the door sign
	var o := _candidate(p["to_tags"])
	if o >= 0 and _entries()[o]["drawn_as"] != STREET:
		var other: Dictionary = _entries()[o]
		var at := out_point(d) - _flat(p["there"])
		if other["door"] >= 0:
			at.y = in_point(_doors()[other["door"]]).y   # its floor, as from the side its own door is on
		_bind(p["to"], other["drawn_as"], other["volume"], other["door"], at)
		return
	var s := _street_entry(p["to"])
	if s < 0:
		misses[p["to"]] = {"at": out_point(d), "nearest": d[2], "distance": 0.0,
			"why": "the depiction draws no street this place's tags allow"}
		return
	street = p["to"]
	_bind(street, STREET, _entries()[s]["volume"], e["door"],
		_street_at(_entries()[s]) if _entries()[s]["origin"] != null else out_point(d) - _flat(p["there"]))


## Where the street with a declared frame lies: there, at the height of the lowest sill of all the doors this depiction
## draws. They are drawn before the first place is learned, so the height never changes. The frame's own height is the
## carriageway's, and people come out of the doors onto the pavement; a higher sill has steps before it (#1199).
## The limit: a single door drawn below the pavement (a cellar's, one at road level) would lower the street to it.
func _street_at(e: Dictionary) -> Vector3:
	var at: Vector3 = e["origin"]
	var sill := INF
	for d: Array in _doors():
		sill = minf(sill, (d[0] as Vector3).y)
	return Vector3(at.x, sill if sill < INF else at.y, at.z)


## Rule 2 seen from the street: the observer stands in the place the depiction's
## STREET entry draws, a street drawn in another place's frame. The street binds
## through the first disclosed passage whose door sign (`to_tags`, `ARC-82`) makes
## a drawn door's entry the candidate: the passage's `here` lands on that door's
## out-point and its `there` on the door's in-point, exactly as when the seat
## starts behind that door. That place anchors the scene; every other passage of
## the street then binds by doorway coincidence (rule 4). No passage with such a
## door sign is a miss, never a guess.
func _bind_street_anchor(place: String, street_entry: int) -> void:
	var entries := _entries()
	for p in passages[place]:
		var c := _candidate(p["to_tags"])
		if c < 0 or c == street_entry:
			continue
		var e: Dictionary = entries[c]
		if e["drawn_as"] == STREET or e["origin"] != null or e["door"] < 0:
			continue
		var d: Array = _doors()[e["door"]]
		street = place
		_bind(place, STREET, entries[street_entry]["volume"], e["door"], out_point(d) - _flat(p["here"]))
		anchor = p["to"]
		_bind(anchor, e["drawn_as"], e["volume"], e["door"], in_point(d) - _flat(p["there"]))
		return
	misses[place] = {"at": Vector3.ZERO, "nearest": "", "distance": INF,
		"why": "no doorway of this street leads to a place a drawn door depicts"}


## The depiction's one STREET entry, checked against the place's tags when they
## are known (the anchor discloses where its door leads, not that place's tags).
func _street_entry(place: String) -> int:
	var found := -1
	var entries := _entries()
	for i in entries.size():
		if entries[i]["drawn_as"] != STREET:
			continue
		if found >= 0:
			return -1   # two streets: which one is never guessed
		found = i
	if found >= 0 and tags.has(place):
		for x in entries[found]["tags"]:
			if not tags[place].has(x):
				return -1
	return found


## Standing in a bound place: every passage it discloses binds its place to the
## drawn door its doorway lands on, or is recorded as a miss (rule 4).
func _bind_doorways(from: String) -> void:
	var used := {}
	for p in drawn_as:
		if p != street:
			used[doors[p]] = p
	var all_doors := _doors()
	var claimed := {}   # door index -> the entry that depicts its place
	var entries := _entries()
	for i in entries.size():
		if entries[i]["door"] >= 0 and entries[i]["drawn_as"] != STREET:
			claimed[entries[i]["door"]] = i
	for p in passages[from]:
		var to: String = p["to"]
		if drawn_as.has(to):
			continue
		var s := _candidate(p["to_tags"])
		if street == "" and s >= 0 and entries[s]["drawn_as"] == STREET and entries[s]["origin"] != null:
			street = to
			_bind(to, STREET, entries[s]["volume"], -1, _street_at(entries[s]))
			continue
		var at := to_scene(from, p["here"])
		var nearest := _nearest_door(at)
		var best: int = nearest[0]
		var best_d: float = nearest[1]
		var label: String = all_doors[best][2] if best >= 0 else ""
		if best < 0 or best_d > DOOR_MATCH:
			# no drawn door here: the place is glued at its passage and drawn as a shell
			_bind(to, SHELL, "", -1, origins[from] + _reached(from, p))
			if shapes.has(from):
				_unsettled[to] = [from, p]
			continue
		if used.has(best):
			misses[to] = {"at": at, "nearest": label, "distance": best_d,
				"why": "that door is already bound to place %s" % used[best]}
			continue
		if claimed.has(best) and tags.has(to) and _candidate(tags[to]) != claimed[best]:
			misses[to] = {"at": at, "nearest": label, "distance": best_d,
				"why": "that door depicts a place tagged %s" % ",".join(entries[claimed[best]]["tags"])}
			continue
		used[best] = to
		_bind_behind_door(to, best, p["there"])


## Where the frame of the place behind passage `p` of `from` lies in the frame of `from`: one wall beyond its floor, or
## with the two doorway points on one spot where the world disclosed no floor (a world without bodies).
func _reached(from: String, p: Dictionary) -> Vector3:
	if not shapes.has(from):
		return _flat(p["here"]) - _flat(p["there"])
	return _across(DoorwayGap.of(shapes[from], p, shapes.get(p["to"], {})).origin())


## `place` is stood in for the first time: its floor is known now, so its frame is set for good, before anything of it is
## drawn and before any other place is bound from it. The doorway the body came through is the one that is in line, not
## another that had told of the place before.
func _settle(place: String) -> void:
	if not _unsettled.has(place) or not shapes.has(place):
		return
	var from: String = _unsettled[place][0]
	var way: Dictionary = _unsettled[place][1]
	for p in passages.get(_stood, []) if _stood != from and origins.has(_stood) and shapes.has(_stood) else []:
		if p["to"] == place and not _by_door(_stood, p):
			from = _stood
			way = p
			break
	origins[place] = origins[from] + _reached(from, way)
	_unsettled.erase(place)


## Notes every doorway of `place` whose other side is known and does not lie opposite it.
func _note_askew(place: String) -> void:
	for g in gaps(place):
		if shapes.has(g.to) and not in_line(place, g):
			askew["%s>%s" % [place, g.to]] = {"from": place, "to": g.to, "distance": _off(place, g),
				"why": "that place was first reached another way" if g.faces() else "the two edges do not face each other"}


## Whether passage `p` of `from` leads through a drawn door of either place.
func _by_door(from: String, p: Dictionary) -> bool:
	var at := to_scene(from, p["here"])
	for place: String in [from, p["to"]]:
		var door := door_of(place)
		if not door.is_empty() and minf(_horizontal(at, out_point(door)), _horizontal(at, in_point(door))) <= DOOR_MATCH:
			return true
	return false


## [the index of the drawn door whose out-point lies nearest scene point `at`, horizontally, or -1; that
## distance].
func _nearest_door(at: Vector3) -> Array:
	var all_doors := _doors()
	var best := -1
	var best_d := INF
	for i in all_doors.size():
		var dd := _horizontal(at, out_point(all_doors[i]))
		if dd < best_d:
			best_d = dd
			best = i
	return [best, best_d]


## R-2 (3D-UP): the first place the observer stands in is one no entry is a candidate for, and it disclosed
## its shape. The depiction's one STREET entry with a declared frame (`PRESENTATION.md` §7 "Frame and
## units") binds the street at that frame, through the first passage whose door sign (`to_tags`, `ARC-82`)
## makes that entry the candidate. The place is then bound from the street side exactly as rule 4 binds it
## walking in: behind the drawn door its doorway lands on (R-1), or, with no drawn door there, glued at
## origin(street) + there - here as a SHELL. A doorway on a door another entry claims is a miss, and nothing
## is bound. With no framed street, or no passage to it (N2), the place anchors at the scene's origin as a
## SHELL, as in a plain depiction. Nothing is guessed (I-3).
func _bind_unanchored(place: String) -> void:
	var s := _street_entry("")
	var e: Dictionary = _entries()[s] if s >= 0 else {"origin": null}
	var ways: Array = passages[place] if e["origin"] != null else []
	for p in ways:
		if _candidate(p["to_tags"]) != s:
			continue
		var origin := _street_at(e)
		var at := origin + _flat(p["there"])
		var nearest := _nearest_door(at)
		var best: int = nearest[0]
		var by_door := best >= 0 and float(nearest[1]) <= DOOR_MATCH
		for other in _entries() if by_door else []:
			if other["door"] == best and other["drawn_as"] != STREET:
				misses[place] = {"at": at, "nearest": _doors()[best][2], "distance": nearest[1],
					"why": "that door depicts a place tagged %s" % ",".join(other["tags"])}
				return
		street = p["to"]
		_bind(street, STREET, e["volume"], -1, origin)
		anchor = place
		if by_door:
			_bind_behind_door(place, best, p["here"])
		else:
			_bind(place, SHELL, "", -1, origin - _reached(place, p))
		return
	anchor = place
	_bind(place, SHELL, "", -1, Vector3.ZERO)


## Bind `place` behind drawn door `at`, its doorway `there` (in its own frame) on the door's in-point: an
## enterable door binds its room's volume (ROOM); a closed door, with nothing drawn behind it, binds the
## place as a SHELL glued there (3D-UP R-1, `ARC-52`), drawn from its disclosure once it is stood in, and
## the door is made passable for it (`SliceShellDoors`).
func _bind_behind_door(place: String, at: int, there: Variant) -> void:
	var d: Array = _doors()[at]
	var volume: String = d[3] if d.size() > 3 else ""
	_bind(place, ROOM if volume != "" else SHELL, volume, at, in_point(d) - _flat(there))


## The scene volume that depicts `place` from now on (a shell's floor or threshold, `SliceShells`).
func set_volume(place: String, volume: String) -> void:
	volumes[place] = volume


## Forget everything learned: the world instance changed (`ARC-45` point 2).
func forget() -> void:
	passages.clear()
	tags.clear()
	origins.clear()
	drawn_as.clear()
	volumes.clear()
	doors.clear()
	misses.clear()
	shapes.clear()
	askew.clear()
	_unsettled.clear()
	_stood = ""
	anchor = ""
	street = ""


func _bind(place: String, how: String, volume: String, door: int, origin: Vector3) -> void:
	drawn_as[place] = how
	volumes[place] = volume
	doors[place] = door
	if origin != Vector3.INF:
		origins[place] = origin
	misses.erase(place)


## A disclosed point as a horizontal scene offset (height dropped).
static func _flat(local: Variant) -> Vector3:
	var p := MineWorldSpace.to_3d(local)
	return Vector3(p.x, 0.0, p.z)


## A length in a place's frame, metres (east, north), as a horizontal scene offset.
static func _across(v: Vector2) -> Vector3:
	return Vector3(v.x, 0.0, -v.y)


static func _horizontal(a: Vector3, b: Vector3) -> float:
	return Vector2(a.x - b.x, a.z - b.z).length()
