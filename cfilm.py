"""cfilm.py: the course's tool saves pictures round the frames in FILM (comma list), whole body from the side."""
import pathlib
C=pathlib.Path("clients/3d-spike/tools/feet_course.gd"); s=C.read_text()
def r(a,b):
    global s
    assert s.count(a)==1,(s.count(a),a); s=s.replace(a,b)
r('	var bodies: Array = []\n	var first := true\n','''	var bodies: Array = []
	_film_on()
	var first := true
''')
r('		h.skeleton.skeleton_updated.connect(_on_updated.bind(h))\n','		h.skeleton.skeleton_updated.connect(_on_updated.bind(h))\n		_who = h\n		_who_id = entry["id"]\n')
s+='''

var _cam: Camera3D
var _who: Human
var _who_id := ""
var _want := {}


func _film_on() -> void:
	for f: String in OS.get_environment("FILM").split(",", false):
		for k in range(int(f) - 20, int(f) + 21):
			_want[k] = f
	var sun := DirectionalLight3D.new()
	sun.rotation_degrees = Vector3(-50, -120, 0)
	sun.shadow_enabled = true
	_stage.add_child(sun)
	var env := WorldEnvironment.new()
	env.environment = Environment.new()
	env.environment.background_mode = Environment.BG_COLOR
	env.environment.background_color = Color(0.80, 0.84, 0.88)
	env.environment.ambient_light_source = Environment.AMBIENT_SOURCE_COLOR
	env.environment.ambient_light_color = Color.WHITE
	env.environment.ambient_light_energy = 0.6
	_stage.add_child(env)
	_cam = Camera3D.new()
	_cam.fov = 45.0
	_stage.add_child(_cam)
	_cam.make_current()
	RenderingServer.render_loop_enabled = false
	RenderingServer.frame_pre_draw.connect(_aim)
	process_frame.connect(func() -> void: RenderingServer.render_loop_enabled = _want.has(_frame))
	RenderingServer.frame_post_draw.connect(_shoot)


func _aim() -> void:
	if is_instance_valid(_who):
		_cam.global_position = _who.global_position + Vector3(-2.6, 0.75, 0.35)
		_cam.look_at(_who.global_position + Vector3(0.0, 0.8, 0.0))


func _shoot() -> void:
	var f := _frame - 1
	if _want.has(f):
		root.get_texture().get_image().save_jpg("%s/%s-%s-%05d.jpg" % [OS.get_environment("FILM_OUT"), _want[f], _who_id, f], 0.92)
'''
C.write_text(s)
M=pathlib.Path("tools/character_pipeline/mwcast/feet.py"); m=M.read_text(); i=m.index('"--headless",\n'); M.write_text(m[:i]+'"--resolution", "720x720",\n'+m[i+len('"--headless",\n'):])
