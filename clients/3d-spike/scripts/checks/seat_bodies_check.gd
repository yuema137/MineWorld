extends SceneTree

## The seat gate never passes a body it did not build (PR S34-f §15 session 14; the CI lane's A/B: with the cast's
## files left as Git LFS pointers, `--sit-points` seated two of 22 bodies and still said "all seat checks pass").
##
##   godot --headless --path clients/3d-spike --script res://scripts/checks/seat_bodies_check.gd
##
## A cast binding naming one character whose glTF is a Git LFS pointer file: `SliceProbeSeat.requested_bodies` must
## list it as missing (with the pointer named), whether every body is requested or that one by name, and never in the
## bodies it seats; a name the pack does not have is missing too. And the gate itself (`_gate`): a seat probe taking
## its bodies from that binding counts the unbuilt one as a failure, and its verdict and exit status are 1. The pointer file is written under the client's
## ignored `shots/` and removed after. Prints `[FAIL] ...` per breach and `seat_bodies_check: PASS` only when none.

const PACK := "user://seat_bodies_check_pack"
const SCENE := "res://shots/checks/seat_bodies_check_pointer.gltf"
const BODY := "pointer-body"

var _fails := 0


func _init() -> void:
	_run.call_deferred()


func _fail(why: String) -> void:
	_fails += 1
	print("[FAIL] %s" % why)


func _write(path: String, text: String) -> void:
	DirAccess.make_dir_recursive_absolute(path.get_base_dir())
	var f := FileAccess.open(path, FileAccess.WRITE)
	f.store_string(text)
	f.close()


## The gate itself, not only its list (red team R6 of the re-check of `0479b908`: the gate's own count of a body it
## could not build was not covered): a seat probe takes its bodies (`_bodies`, every body requested, as the gate runs)
## from the pointer binding, and its verdict and exit status must be failed with the town figure seated beside it.
func _gate() -> void:
	var cast := SliceCast.new()
	cast.looks = {"a-look": BODY}
	cast._pack_dir = ProjectSettings.globalize_path(PACK)
	var probe := SliceProbeSeat.new()
	var bodies: Array = probe._bodies(cast)
	var verdict := probe._seat_verdict()
	var status := probe._exit_status()
	print("GATE bodies %s, %d counted failures, verdict %d, exit status %d" % [bodies.map(func(b: Array) -> String:
		return b[0]), probe._fails, verdict, status])
	if probe._fails < 1:
		_fail("the gate counted no failure for %s, which it could not build" % BODY)
	if verdict != 1 or status != 1:
		_fail("the gate's verdict %d / exit status %d with %s unbuilt: not failed" % [verdict, status, BODY])
	probe.free()


func _run() -> void:
	_write(ProjectSettings.globalize_path(SCENE),
		"version https://git-lfs.github.com/spec/v1\noid sha256:0\nsize 1\n")
	var manifest := {"format": 1, "id": BODY, "scene": SCENE, "material": "MW_Cast", "stature_m": 1.7,
		"authored_height_m": 1.7, "clips": {"walk_mps": 1.0, "jog_mps": 2.5}}
	_write(ProjectSettings.globalize_path(PACK).path_join(SliceCast.CHARACTERS).path_join(BODY).path_join(
		SliceCast.MANIFEST), JSON.stringify(manifest))
	for only: PackedStringArray in [PackedStringArray(), PackedStringArray([BODY]), PackedStringArray(["no-such-body"])]:
		var cast := SliceCast.new()
		cast.looks = {"a-look": BODY}
		cast._pack_dir = ProjectSettings.globalize_path(PACK)
		var got := SliceProbeSeat.requested_bodies(cast, only)
		var seated: Array = (got["bodies"] as Array).map(func(b: Array) -> String: return b[0])
		var missing: Array = (got["missing"] as Array).map(func(m: Array) -> String: return "%s: %s" % [m[0], m[1]])
		print("BODIES only %s: seated %s, missing %s" % [only, seated, missing])
		var want := BODY if only.is_empty() or only[0] == BODY else "no-such-body"
		if seated.has(want):
			_fail("%s was seated though it has no body" % want)
		if not missing.any(func(m: String) -> bool: return m.begins_with(want + ":")):
			_fail("%s is not reported missing (only %s)" % [want, only])
		if want == BODY and not missing.any(func(m: String) -> bool: return "Git LFS pointer" in m):
			_fail("the missing body's reason does not name the LFS pointer: %s" % [missing])
	_gate()
	DirAccess.remove_absolute(ProjectSettings.globalize_path(SCENE))
	print("seat_bodies_check: %s" % ("PASS" if _fails == 0 else "FAIL, %d" % _fails))
	await SliceQuit.when_drained(self, 0 if _fails == 0 else 1)
