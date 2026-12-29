extends SceneTree

## A drawn rail falls with the ground (#1149), headless:
##
##   godot --headless --path clients/3d-spike --script res://scripts/checks/rail_slope_check.gd
##
## `DepictionEdges` draws one rail 10 m long, along each of the four directions, on level ground and falling 1 m. At both
## ends the top of its upper bar and the top of what the camera meets lie the rail's height over the ground there, and
## every post stands on the ground.
##
## Prints `[FAIL] …` lines and `rail_slope_check: PASS|FAIL`; exits non-zero on a failure.

const RAIL := {"kind": "rail", "height_m": 0.9, "width_m": 0.08, "posts_m": 1.8}
const SAME_M := 0.02

var _fails := 0


func _init() -> void:
	for fall: float in [0.0, 1.0]:
		for way: Vector3 in [Vector3.RIGHT, Vector3.LEFT, Vector3.BACK, Vector3.FORWARD]:
			var g := Node3D.new()
			var from := Vector3(3.0, 0.5, -2.0)
			var to := from + way * 10.0 + Vector3.DOWN * fall
			DepictionEdges._draw(g, RAIL, from, to, null)
			var bars := g.get_children().filter(func(n: Node) -> bool:
				return n is MeshInstance3D and ((n as MeshInstance3D).mesh as BoxMesh).size.z > 5.0)
			var body := g.get_children().filter(func(n: Node) -> bool: return n is StaticBody3D)[0] as StaticBody3D
			var tops := {
				"the bars": bars.map(func(n: MeshInstance3D) -> Array: return _ends(n.transform, (n.mesh as BoxMesh).size)),
				"what the camera meets": [_ends(body.transform, ((body.get_child(0) as CollisionShape3D).shape as BoxShape3D).size)],
			}
			for what: String in tops:
				for k in 2:
					var ground: Vector3 = [from, to][k]
					var top: float = tops[what].map(func(e: Array) -> float:
						return (e[0] if (e[0] as Vector3).distance_to(ground) < (e[1] as Vector3).distance_to(ground) else e[1]).y).max()
					_check(absf(top - ground.y - 0.9) < SAME_M, "falling %.0f m toward %s: %s end %.1f m over the ground at end %d"
						% [fall, way, what, 0.9, k], "%.2f m" % (top - ground.y))
			var posts := g.get_children().filter(func(n: Node) -> bool:
				return n is MeshInstance3D and ((n as MeshInstance3D).mesh as BoxMesh).size.z < 1.0)
			_check(posts.size() == 7, "falling %.0f m toward %s: seven posts" % [fall, way], str(posts.size()))
			var off := 0.0
			for post: MeshInstance3D in posts:
				var along := (post.position - from).dot(way) / 10.0
				off = maxf(off, absf(post.position.y - (post.mesh as BoxMesh).size.y * 0.5 - from.lerp(to, along).y))
			_check(off < SAME_M, "falling %.0f m toward %s: every post stands on the ground" % [fall, way], "%.2f m off" % off)
			g.free()
	print("rail_slope_check: %s" % ("PASS" if _fails == 0 else "FAIL"))
	await SliceQuit.when_drained(self, 0 if _fails == 0 else 1)


## The middles of the upper edges at both ends of a box that lies along its z.
func _ends(at: Transform3D, size: Vector3) -> Array:
	return [at * Vector3(0.0, size.y * 0.5, size.z * 0.5), at * Vector3(0.0, size.y * 0.5, -size.z * 0.5)]


func _check(ok: bool, what: String, found: String) -> void:
	if not ok:
		_fails += 1
	print("  ok: %s" % what if ok else "[FAIL] %s: %s" % [what, found])
