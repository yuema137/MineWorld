p="clients/3d-spike/scripts/places/shells.gd"; s=open(p).read()
a="	var floor_d: Dictionary = shape.get(\"floor\", {})\n	var lo := _m(floor_d.get(\"min\", {}))\n	var hi := _m(floor_d.get(\"max\", {}))\n	volumes[place] ="
assert s.count(a)==1
b="""	var floor_d: Dictionary = shape.get("floor", {})
	var lo := _m(floor_d.get("min", {}))
	var hi := _m(floor_d.get("max", {}))
	var style := style_for(layout.tags.get(place, []))
	if style["wall"] != null and not "outdoor" in layout.tags.get(place, []):
		var tall := float(style["wall"].get("height_m", 2.7))
		var t := Vector2.ONE * SliceClientBodies.WALL_THICKNESS
		_box(node, origin, lo - t, hi + t, tall, tall + FLOOR_T, _material("wall", style["wall"]), false)
		var c := (_at(origin, lo) + _at(origin, hi)) * 0.5
		var size := (_at(origin, hi) - _at(origin, lo)).abs()
		Build.box_blocker(node, node.to_local(c + Vector3(0.0, tall + FLOOR_T * 0.5, 0.0)), Vector3(size.x, FLOOR_T, size.z))
	volumes[place] ="""
open(p,"w").write(s.replace(a,b))
# walls and ceiling at the height the world's walls have (3.0 m), and the house cut up to the slab's top
p="presentation/mineworld-default/3D/places/shells.yaml"; s=open(p).read()
assert s.count('"height_m": 2.7')==1; open(p,"w").write(s.replace('"height_m": 2.7','"height_m": 3.0'))
p="clients/3d-spike/scripts/places/shell_doors.gd"; s=open(p).read()
a="	box.size.y -= INSET * 3.0\n"
assert s.count(a)==1; open(p,"w").write(s.replace(a,a+"	box.size.y += INSET + SliceShells.FLOOR_T\n"))
