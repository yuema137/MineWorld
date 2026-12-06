#!/usr/bin/env python3
"""Own the character's import settings: the two BoneMaps, and the texture flags.

Godot writes `_subresources={}` when it first imports a GLB, and the retarget
settings live inside that dictionary. They are reachable from the editor's
Advanced Import dialog, but this project has no committed editor session, so the
settings are written here instead — which also makes them reviewable as a diff
rather than as a binary blob nobody can see into.

The six options below are the whole retarget contract, and the reason each is
set the way it is:

* **bone_map** — the committed profile mapping (`make_bonemaps.gd`).
* **rename_bones** — rewrites `mixamorig_LeftArm` / `DEF-upper_arm.L` to the
  profile's `LeftUpperArm`. This is what makes one animation set portable across
  characters; without it the tracks address names only one rig has.
* **apply_node_transforms** — Blender bakes a −90° X quaternion on the root of
  its glTF exports. Quaternius's rig carries it, ours does not. Set it on BOTH
  or a clip plays with the character lying on its back and nothing in the log
  says why.
* **overwrite_axis** — rewrites each bone's rest onto the profile's axis
  convention (+Y parent→child). Godot's own docs call this the most important
  option for sharing animations.
* **fix_silhouette** — rotates an A-posed rest toward the profile's T-pose
  reference. The CharMorph character is A-posed and the Quaternius clips are
  authored on a T-pose, so the character needs it and the clips do not. The feet
  are filtered out: silhouette fixing rotates a foot to point at its toe, which
  tips the whole foot forward and leaves the character on tiptoe.
* **normalize_position_tracks** — stores hip height as the skeleton's
  motion_scale so one clip set serves a 1.68 m and a 1.80 m person. Note it
  rescales *position* tracks only; stride length is baked into leg *rotation*,
  so it does not fix foot sliding. That is tuned in `human.gd`.

---

**The texture flags, and why this file owns them too.**

Godot writes a texture's `.import` on first sight and nobody looks at it again.
That left every character map on this project's defaults, and two of those
defaults were wrong in ways that look like art problems rather than settings:

* **`mipmaps/generate=false`.** A 2048 face albedo on a head that covers 60–200
  screen pixels means one pixel spans ten to thirty texels. With no mip chain
  the sampler takes a single arbitrary texel per pixel, so the pore and crease
  detail that should average into the *form* of a nose and a mouth aliases into
  per-pixel noise instead. The face reads as a featureless smear, and no amount
  of brightening fixes it. The same sampling on `hair_opacity.png`, whose strand
  field is far finer than a pixel at this distance, is what produced the
  yellow-tan speckling over the hair: alpha-to-coverage dithering a randomly
  sampled alpha.
* **`compress/normal_map=0` on the normal maps.** It tags a texture as normal
  data so the importer packs and filters it as such. It is set correctly here
  now, but honesty about the evidence: the A/B render that fixed the face
  changed *only* mipmaps, so the mipmap flag is the demonstrated cause and this
  one is correctness rather than a measured improvement.

Godot 4 decides a texture's colour space at the material (an albedo slot samples
sRGB, a normal slot does not), so there is no `flags/srgb` to set here; a first
attempt wrote one and the importer silently dropped it.

Both flags are now written here, per texture, by role.

---

**The cast's base colours, and the release size (`DEP-160`, Q-S26-5 O-1).**

Every cast character the pipeline exports carries one 2048² base colour named
`<id>_base_color.png` (PIPELINE.md §9, stored once). Godot imports a new one
Lossless, about 6.2 MB each in the exported pack and almost incompressible, and
22 of them were 132 MB of `3d.pck`. The `cast_albedo` role below imports them as
Basis Universal UASTC with rate-distortion optimisation: one file per texture,
transcoded at load to the GPU's own format (BC7 on desktop, ASTC/ETC2 where a
GPU has no BC), so the macOS universal export needs no second ASTC copy. The
role is applied by file name, not by a list, so a character that lands later is
covered by running this tool, and `--check` reports one that was not.

The shipped size is 1024² (`DEP-162`, operator ruling 2026-10-20 amending
Q-S26-5): `process/size_limit=1024` halves each side at import, and the source
stays 2048², so a later ruling can raise it without re-exporting a body. At the
client's closest framing, a first-person eye half a metre from a face (two
0.25 m body radii touching, FOV 70°), the 1024² map is measurably softer than
2048² (`DEP-162` has the numbers); the operator accepted that for the release
size. At 1024² the RDO loss is 1.0: the map is a quarter of the bytes, and the
lower loss keeps what detail is left.

The operator's 2026-10-26 ruling makes 1024² the shipped edge of *every*
character base colour, not only the cast's, so the town body's albedo maps
(the `albedo` role: `face_bc.jpg` was 2048², `hair_strands.png` 2048×1024) take
the same `CHARACTER_BASE_COLOUR_PX` cap.

The operator's ruling (asked 2026-10-27 as option A, given 2026-11-29: "更加精细")
restores the *protagonist's* base
colour to 2048², because the player looks at her more than at anyone else; every
other character keeps 1024². The cap is therefore chosen by the character's role,
not by a file name: the client's resource index
(`assets/characters/cast/index.json`) gives each reference body a `role` and its
`scene`, and every `*_base_color.png` beside a `protagonist` scene takes the
`protagonist_albedo` texture role (`PROTAGONIST_BASE_COLOUR_PX`). A body with any
other role, or none, keeps `CHARACTER_BASE_COLOUR_PX`. Promoting a different
character to protagonist is a change to the index, not to this file.

  python3 clients/3d-spike/tools/patch_imports.py           write, report changes
  python3 clients/3d-spike/tools/patch_imports.py --check   exit 1 if a cast
                                                            base colour differs
"""

from __future__ import annotations

import glob
import json
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
PROJ = os.path.dirname(HERE)

TARGETS = [
    # (.import file, skeleton node path, bone map, fix silhouette)
    # The path is the imported *scene* path, not the glTF node name: the GLB now
    # comes out of Blender, which nests the skeleton under the armature object.
    ("assets/characters/vitruvian/vitruvian.glb.import",
     "mixamo_vitruvian/Skeleton3D",
     "res://assets/characters/vitruvian/vitruvian_bonemap.tres", True),
    ("assets/characters/quaternius_ual.glb.import", "Rig/Skeleton3D",
     "res://assets/characters/quaternius_ual_bonemap.tres", False),
]


# role -> the .import keys this tool owns, with their values.
# compress/mode 4 is Basis Universal; Godot 4.7 encodes UASTC, which keeps BC7's
# quality (skin and the hair alpha mask showed blocking only under DXT, which is
# why these maps were Lossless before DEP-161). Level and RDO loss were chosen from
# rendered close-ups (DEP-160 for the cast, DEP-161 for the town body's maps);
# detect_3d off so an editor session never rewrites the mode.
BASIS = {
    "mipmaps/generate": "true",
    "compress/mode": "4",
    "compress/uastc_level": "0",
    "detect_3d/compress_to": "0",
}
# The shipped edge of every character base colour, cast and town body alike
# (DEP-162; operator ruling 2026-10-26 extends it to every character's base
# colour, overriding Q-S26-5). A map already this small or smaller is untouched:
# Godot's size_limit only scales down.
CHARACTER_BASE_COLOUR_PX = "1024"
# The protagonist role's edge (DEP-162 dated note, operator ruling 2026-11-29): her
# authored 2048² map ships unscaled.
PROTAGONIST_BASE_COLOUR_PX = "2048"
PROTAGONIST = "protagonist"
ROLES = {
    "albedo": {**BASIS, "compress/rdo_quality_loss": "1.0", "compress/normal_map": "0",
               "process/size_limit": CHARACTER_BASE_COLOUR_PX},
    # roughness, the hair opacity mask: an alpha-to-coverage mask keeps the low loss
    "linear": {**BASIS, "compress/rdo_quality_loss": "1.0", "compress/normal_map": "0"},
    "normal": {**BASIS, "compress/rdo_quality_loss": "4.0", "compress/normal_map": "1"},
    "cast_albedo": {**BASIS, "compress/rdo_quality_loss": "1.0", "compress/normal_map": "0",
                    "process/size_limit": CHARACTER_BASE_COLOUR_PX},
    "protagonist_albedo": {**BASIS, "compress/rdo_quality_loss": "1.0", "compress/normal_map": "0",
                           "process/size_limit": PROTAGONIST_BASE_COLOUR_PX},
}

# Every cast base colour, by the pipeline's stored-once name (PIPELINE.md §9).
CAST_BASE_COLOURS = "assets/characters/**/*_base_color.png.import"
# The client's resource index: each reference body's `role` and `scene`.
INDEX = "assets/characters/cast/index.json"

TEXTURE_DIR = "assets/characters/vitruvian/textures"
TEXTURE_ROLES = {
    "face_bc.jpg": "albedo", "body_bc.jpg": "albedo", "hair_bc.jpg": "albedo",
    "iris.jpg": "albedo", "sclera.jpg": "albedo", "mouth.jpg": "albedo",
    "tee_bc.jpg": "albedo", "denim_bc.jpg": "albedo",
    "face_rough.jpg": "linear", "body_rough.jpg": "linear",
    "hair_opacity.png": "linear", "hair_card.png": "albedo", "hair_strands.png": "albedo",
    "face_n.jpg": "normal", "body_n.jpg": "normal", "fabric_n.jpg": "normal",
}


def patch_texture(path: str, role: str, write: bool = True) -> bool:
    """Set the role's keys in one texture `.import`; True if the file differs (and, with
    `write`, was rewritten)."""
    want = ROLES[role]
    text = open(path).read()
    lines = text.splitlines()
    out, seen = [], set()
    for line in lines:
        key = line.split("=", 1)[0].strip()
        if key in want:
            out.append(f"{key}={want[key]}")
            seen.add(key)
        else:
            out.append(line)
    # keys Godot omitted because they were at their default have to be inserted
    missing = [k for k in want if k not in seen]
    if missing:
        at = max(i for i, ln in enumerate(out) if ln.startswith("compress/")) + 1
        for k in missing:
            out.insert(at, f"{k}={want[k]}")
    new = "\n".join(out) + "\n"
    if new == text:
        return False
    if write:
        open(path, "w").write(new)
    return True


def protagonist_dirs() -> set[str]:
    """The folders of every body the index gives the protagonist role (its `scene`'s folder)."""
    index = json.load(open(os.path.join(PROJ, INDEX)))
    dirs = set()
    for character, entry in sorted(index["characters"].items()):
        if entry.get("role") != PROTAGONIST:
            continue
        scene = str(entry.get("scene", ""))
        if not scene.startswith("res://"):
            raise SystemExit(f"{INDEX}: {character} has the {PROTAGONIST} role but no res:// scene")
        path = os.path.join(PROJ, scene.removeprefix("res://"))
        if not os.path.isfile(path):
            raise SystemExit(f"{INDEX}: {character}'s {PROTAGONIST} scene {scene} does not exist")
        dirs.add(os.path.dirname(path))
    return dirs


def cast_base_colours() -> list[tuple[str, str]]:
    """Every character base colour with its texture role: by the character's role, never its name. A protagonist
    folder with no base colour is refused, so a role that promotes nothing never passes silently."""
    protagonists = protagonist_dirs()
    paths = sorted(glob.glob(os.path.join(PROJ, CAST_BASE_COLOURS), recursive=True))
    for folder in sorted(protagonists):
        if not any(os.path.dirname(p) == folder for p in paths):
            raise SystemExit(f"{os.path.relpath(folder, PROJ)}: a {PROTAGONIST} scene's folder with no "
                             f"*_base_color.png.import")
    return [(p, "protagonist_albedo" if os.path.dirname(p) in protagonists else "cast_albedo") for p in paths]


def check() -> int:
    """Exit status 1 if any cast base colour or town-body map's `.import` is off its role."""
    paths = cast_base_colours()
    paths += [(os.path.join(PROJ, TEXTURE_DIR, name + ".import"), role)
              for name, role in sorted(TEXTURE_ROLES.items())]
    drift = [p for p, r in paths if not os.path.exists(p) or patch_texture(p, r, write=False)]
    for p in drift:
        print(f"  differs: {os.path.relpath(p, PROJ)}")
    print(f"{len(paths)} owned texture import(s), {len(drift)} off their role")
    return 1 if drift or not paths else 0


def subresources(node_path: str, bone_map: str, fix_silhouette: bool) -> str:
    opts = [
        f'"retarget/bone_map": Resource("{bone_map}")',
        '"retarget/bone_renamer/rename_bones": true',
        '"retarget/rest_fixer/apply_node_transforms": true',
        '"retarget/rest_fixer/overwrite_axis": true',
        '"retarget/rest_fixer/normalize_position_tracks": true',
        '"retarget/rest_fixer/reset_all_bone_poses_after_import": false',
        f'"retarget/rest_fixer/fix_silhouette/enable": {str(fix_silhouette).lower()}',
        '"retarget/rest_fixer/fix_silhouette/threshold": 15.0',
        '"retarget/rest_fixer/fix_silhouette/filter": Array[String](["LeftFoot", "RightFoot", "LeftToes", "RightToes"])',
    ]
    # Godot writes the keys sorted; so does this tool, so a second run changes nothing.
    body = ",\n".join(sorted(opts))
    return ('_subresources={\n"nodes": {\n"PATH:%s": {\n%s\n}\n}\n}' % (node_path, body))


def main() -> int:
    changed = 0
    for rel, node_path, bone_map, fix in TARGETS:
        path = os.path.join(PROJ, rel)
        if not os.path.exists(path):
            print(f"  missing {rel} — run `godot --headless --path . --import` first")
            return 1
        text = open(path).read()
        block = subresources(node_path, bone_map, fix)
        out, seen = [], False
        depth = 0  # open braces of the old `_subresources` block still to skip
        for line in text.splitlines():
            if depth:
                depth += line.count("{") - line.count("}")
                continue
            if seen and line.strip() == "}" and out[-1].endswith("}"):
                continue  # a stray brace an earlier version of this tool left after the block
            if line.startswith("_subresources="):
                out.append(block)
                seen = True
                # The block spans one line (`{}`) or several nested ones; skip to its closing brace.
                depth = line.count("{") - line.count("}")
                continue
            out.append(line)
        if not seen:
            print(f"  {rel}: no _subresources line")
            return 1
        new = "\n".join(out) + "\n"
        if new != text:
            open(path, "w").write(new)
            changed += 1
            print(f"  patched {rel}  (fix_silhouette={fix})")
        else:
            print(f"  unchanged {rel}")
    for name, role in sorted(TEXTURE_ROLES.items()):
        tp = os.path.join(PROJ, TEXTURE_DIR, name + ".import")
        if not os.path.exists(tp):
            print(f"  missing {name}.import — import the project first")
            continue
        if patch_texture(tp, role):
            changed += 1
            print(f"  patched {name:<18} as {role}")
    for tp, role in cast_base_colours():
        if patch_texture(tp, role):
            changed += 1
            print(f"  patched {os.path.relpath(tp, PROJ)} as {role}")
    print(f"{changed} file(s) changed; re-run `godot --headless --path . --import`")
    return 0


if __name__ == "__main__":
    sys.exit(check() if sys.argv[1:] == ["--check"] else main())
