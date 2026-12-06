# SPDX-License-Identifier: MIT
# The finger-fold check on the pose sheet's hand close-ups (PR S26-ac AC-7; PIPELINE.md §15).
#
# A closed, consistently wound skin shows only its front faces: depth testing hides every back face behind one. Where
# the skin folds through itself (fingers turned about the wrong axis swing across each other, #652's Z-axis curl), a
# back face is drawn in front. So the frame is drawn once more with every mesh of the body replaced by an unshaded,
# double-sided material that paints front faces black and back faces pure red, and the red pixels are counted. A
# connected red region of more than `EDGE_PX` pixels fails: up to that many are the 4x MSAA's edge allowance (a
# silhouette pixel half covered by a back face). It measures; nothing here sets a pose.
extends RefCounted

## The largest connected run of back-face pixels a frame may hold (the MSAA 4x edge allowance, AC-7).
const EDGE_PX := 4
const SHADER := """
shader_type spatial;
render_mode unshaded, cull_disabled, shadows_disabled, fog_disabled;
void fragment() {
	ALBEDO = FRONT_FACING ? vec3(0.0) : vec3(1.0, 0.0, 0.0);
}
"""


## Draw `vp` once with `body`'s meshes swapped for the front/back material, then restore them. Returns
## {"back_px": all red pixels, "largest_px": the largest 4-connected red region, "regions": regions over EDGE_PX,
## "pass": largest_px <= EDGE_PX}.
static func measure(tree: SceneTree, vp: SubViewport, body: Node) -> Dictionary:
	var shader := Shader.new()
	shader.code = SHADER
	var mat := ShaderMaterial.new()
	mat.shader = shader
	var saved := {}
	for mi: MeshInstance3D in body.find_children("*", "MeshInstance3D", true, false):
		if mi.visible:
			saved[mi] = mi.material_override
			mi.material_override = mat
	await tree.process_frame
	await RenderingServer.frame_post_draw
	var img := vp.get_texture().get_image()
	for mi: MeshInstance3D in saved:
		mi.material_override = saved[mi]
	return count(img)


## The red (back-face) pixels of `img` and their 4-connected regions.
static func count(img: Image) -> Dictionary:
	var w := img.get_width()
	var h := img.get_height()
	var red := PackedByteArray()
	red.resize(w * h)
	var total := 0
	for y in h:
		for x in w:
			var c := img.get_pixel(x, y)
			if c.r > 0.5 and c.g < 0.25 and c.b < 0.25:
				red[y * w + x] = 1
				total += 1
	var largest := 0
	var regions := 0
	var stack := PackedInt32Array()
	for i in red.size():
		if red[i] != 1:
			continue
		red[i] = 2
		stack.append(i)
		var size := 0
		while not stack.is_empty():
			var j := stack[stack.size() - 1]
			stack.remove_at(stack.size() - 1)
			size += 1
			var x := j % w
			var y := j / w
			for n: int in [j - 1 if x > 0 else -1, j + 1 if x < w - 1 else -1, j - w if y > 0 else -1,
					j + w if y < h - 1 else -1]:
				if n >= 0 and red[n] == 1:
					red[n] = 2
					stack.append(n)
		largest = maxi(largest, size)
		if size > EDGE_PX:
			regions += 1
	return {"back_px": total, "largest_px": largest, "regions": regions, "pass": largest <= EDGE_PX}
