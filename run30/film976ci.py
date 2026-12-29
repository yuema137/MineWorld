src=open("film976.py").read()
def r(a,b,n):
    global src
    assert src.count(a)==n,(src.count(a),a); src=src.replace(a,b)
# draw only what is photographed: the software renderer takes about a second a frame
shot="""await _shot("""
r("		await RenderingServer.frame_post_draw\n		get_viewport().get_texture().get_image().save_png(","		await _shot(",1)
r("				await RenderingServer.frame_post_draw\n				get_viewport().get_texture().get_image().save_png(","				await _shot(",1)
r("func _walls(place: String, on: bool) -> void:\n","""func _shot(path: String) -> void:
	RenderingServer.render_loop_enabled = true
	for i in 4:
		await RenderingServer.frame_post_draw
	get_viewport().get_texture().get_image().save_png(path)
	RenderingServer.render_loop_enabled = false


func _walls(place: String, on: bool) -> void:
""",1)
exec(src)
