# SPDX-License-Identifier: GPL-2.0-or-later
"""Validation support (PIPELINE.md §15.3, Validation): orthographic side and back renders of a body's head and
neck, with a known pixel <-> metre mapping, for reading the tragion and C7 on the mesh itself.

Not a pipeline stage and never run by the driver. It uses Blender's Python API, so it carries the Blender
scripts' licence (`../blender/LICENSE`). Run, for one body:

    blender --background --factory-startup --python ortho_neck.py -- \
        <out_dir> <body.gltf> <centre_height_m> <span_m>

Writes `<out_dir>/<body>_side.png` (the body's left side, its front to image right), `<body>_back.png` and
`<body>_mapping.json` (resolution, span and centre height: pixel row v is at height centre + (0.5 - v / res)
x span, glTF metres).
"""

import json
import math
import sys
from pathlib import Path

import bpy

argv = sys.argv[sys.argv.index("--") + 1 :]
out, src, cy, span = Path(argv[0]), argv[1], float(argv[2]), float(argv[3])
out.mkdir(parents=True, exist_ok=True)
RES = 1200
bpy.ops.wm.read_factory_settings(use_empty=True)
bpy.ops.import_scene.gltf(filepath=src)
name = Path(src).stem
scene = bpy.context.scene
engines = [e.identifier for e in bpy.types.RenderSettings.bl_rna.properties["engine"].enum_items]
scene.render.engine = "BLENDER_EEVEE_NEXT" if "BLENDER_EEVEE_NEXT" in engines else "BLENDER_EEVEE"
scene.view_settings.view_transform = "Standard"
world = bpy.data.worlds.new("w")
scene.world = world
world.use_nodes = True
world.node_tree.nodes["Background"].inputs[0].default_value = (0.85, 0.85, 0.85, 1)
world.node_tree.nodes["Background"].inputs[1].default_value = 1.0
sun = bpy.data.objects.new("sun", bpy.data.lights.new("sun", "SUN"))
sun.data.energy = 2.5
sun.rotation_euler = (math.radians(45), 0, math.radians(60))
scene.collection.objects.link(sun)
cam = bpy.data.objects.new("cam", bpy.data.cameras.new("cam"))
scene.collection.objects.link(cam)
scene.camera = cam
cam.data.type = "ORTHO"
cam.data.ortho_scale = span
cam.data.clip_end = 100
scene.render.resolution_x = scene.render.resolution_y = RES
# glTF (x, y, z) imports as Blender (x, -z, y): the glTF height is Blender z, the body's front Blender -Y.
views = {
    "side": ((10.0, 0.0, cy), (math.radians(90), 0, math.radians(90))),
    "back": ((0.0, 10.0, cy), (math.radians(90), 0, math.radians(180))),
}
for view, (loc, rot) in views.items():
    cam.location = loc
    cam.rotation_euler = rot
    scene.render.filepath = str(out / f"{name}_{view}.png")
    bpy.ops.render.render(write_still=True)
(out / f"{name}_mapping.json").write_text(json.dumps({"res": RES, "span_m": span, "centre_height_m": cy}))
print("rendered", name)
