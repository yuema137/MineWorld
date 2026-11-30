## The rigged human body: CC0 geometry, MineWorld materials, Quaternius motion.
##
## This replaces the capsule mannequin that `npc.gd` used to build from
## primitives. `npc.gd` still owns *behaviour* -- where a person walks, which
## pose they hold -- and this file owns the *body*. The split matters because
## the body is now an imported asset with a licence trail
## (`docs/CHARACTER_ASSET_AUDIT.md`) while the behaviour is still ours.
##
## FACING: the character's rest pose faces its own local **+Z**, which is the
## convention `npc.gd` already steers by and the same one Godot's
## `SkeletonProfileHumanoid` defines for a humanoid reference pose. Nothing had
## to change for the swap, and `--drive` still prints world-space facing so a
## regression here is one line of output rather than a squint at a screenshot.
##
## SCALE: the authored figure measures 1.7670 m (sole to crown; the gathered
## hair reaches 1.8026 and is deliberately not counted -- see character_model.py). An instance is scaled by
## `height / 1.7688`, which is the rule `docs/HUMANOID_PROFILE.md` states and
## the reason `height_mm` in the server means something visible here.
##
## Materials are re-authored rather than imported: the GLB ships bare materials
## and the textures are separate CC0 files. That is also what `DEP-8`'s
## coherence procedure asks for -- material authority stays with the project, so
## a borrowed asset stops announcing that it was borrowed.
class_name Human
extends Node3D

const SRC := "res://assets/characters/vitruvian/vitruvian.glb"
## The route D+ candidate for the default character: one Meshy generation,
## made game-ready and rigged on the same 52-joint skeleton, so the bone map,
## the clips and this file's posing apply unchanged
## (docs/references/CHARACTER_ROUTE_D_PLUS.md). Only the player is built from
## it; the townspeople keep `SRC`.
const SRC_D := "res://assets/characters/meshy_d/meshy_d.glb"
## Its one material, which keeps its own baked texture.
const MESHY_MATERIAL := "MW_Meshy"
## The standing loop every body plays: the 100STYLE `Neutral` idle (CC BY 4.0, `DEP-146`, `LICENSE.100style.txt`),
## retargeted at import through the same bone map and humanoid profile as every body (PR S26-c-pose).
const STAND_LIB := "res://assets/characters/stand_lib.glb"
## Sitting down, sitting and getting up: recorded CMU motion capture takes, one per seat kind (`DEP-165`,
## `LICENSE.cmu-mocap.txt`; PR S34-f C1), converted by `tools/blender/clip_from_bvh.py`. Each set is one take of one
## performer: a chair-height seat (114_05) and a high stool (13_03). Beside each GLB its sidecar (`.json`) holds the
## take's seated hips height and, per transition, the hips' horizontal path, which the clips do not play (SD-34f-2).
const SIT_SETS := {
	"chair": "res://assets/characters/sit_chair_lib.glb",
	"stool": "res://assets/characters/sit_stool_lib.glb",
}
## Where each set's performer rests the feet while seated, as the takes are recorded (forward kinematics over the BVH,
## `feet_track.py`, PR S34-f §15 session 5): on the floor in both -- 114_05's seated stretch 1460-1575 has both ankles
## 0.056-0.062 m over the take's floor, 13_03's 580-895 0.052-0.061 m, as both performers stand (0.054-0.064 m). (The
## stool rung of 13_03's second stretch is not in the clips; session 4's "footrest" reading was wrong.) The fit keeps
## a still seated body's planted feet on the floor, and the seat probe judges them against it, where the take rests
## them on it (`scripts/check_cast.py` SIT_FEET_ON_FLOOR, the same fact).
const SIT_FEET_ON_FLOOR := {"chair": true, "stool": true}
## The clips of each set, as each GLB names them.
const SIT_CLIPS := ["SitDown", "SitIdle", "StandUp"]
## The cross-fade between a transition's clip and the state it leaves or enters: the engine's own state-machine
## blend (`xfade_time`), long enough to hide the seam between a recorded clip's first frame and whatever pose the
## body is in, short against the clips (2-3 s).
const SEAT_XFADE_S := 0.2
const CLIPS := "res://assets/characters/quaternius_ual.glb"
const TEX := "res://assets/characters/vitruvian/textures/"

## Which body a person is built from. `TOWN` is the CharMorph body every
## townsperson shares; `REFERENCE` is the default character's own slot.
enum Body { TOWN, REFERENCE }

## Measured from the baked GLB, not assumed. `tools/blender/character_model.py` prints it.
## It moved from 1.7799 when the body was re-baked through CharMorph's Ultra
## Feminine morph and the shoes stopped being a swept tube.
const CANONICAL_HEIGHT := 1.7670

## Ground speed each clip is authored at, **measured on this character** by
## `tools/measure_stride.gd`: it samples a foot relative to the hips across one
## cycle, takes the peak-to-peak travel as one stride, and a cycle holds two.
##
## These have to be measured and they have to be measured here, not on the
## animation rig. `Normalize Position Tracks` rescales *position* tracks; stride
## lives in the leg *rotations* applied to our limb lengths, so it survives
## normalisation untouched and differs from the Quaternius mannequin's
## (1.021 / 2.503 m/s on its own skeleton, 1.063 / 2.660 on ours).
##
## The first version of this file guessed 1.35 and 3.10. At the controller's
## real 1.45 m/s that guess ran the clip ~30% too slow, which is precisely the
## skating this constant exists to prevent.
const WALK_CLIP_MPS := 1.063
const JOG_CLIP_MPS := 2.660

## Body -> PackedScene, and Body -> AnimationLibrary.
## Whether bodies built from now on get runtime foot grounding (PR S36-P4). The pose-sheet probe builds them
## without it, so that S36-P2's G-4w judges the asset and not the IK that would hide its defects (F-P4-2).
static var foot_grounding := true
static var _scenes: Dictionary = {}
static var _libs: Dictionary = {}
static var _mats: Dictionary = {}

var skeleton: Skeleton3D
var _tree: AnimationTree
var _posture: Posture
## Keeps the soles on the floor (`ground_contact.gd`); stood down while seated.
var _ground: GroundContact
## Each planted foot on its own ground (`foot_grounding.gd`, PR S36-P4); null when [member foot_grounding] was off.
var _feet: FootGrounding
var _speed := 0.0
var _sitting := false
var _seat_y := 0.45
## The seat being sat on ([method sit_on]): its surface height, and the two hips-over-seat values the fit's height
## takes -- the take's own (the feet ungrounded) and the grounded one ([method _measure_seat_grounded], the feet on
## the floor by `DEP-144`'s IK) -- and which of them [member _seat_y] holds now. The fit uses the grounded value only
## while the IK actually stands the feet on a drawn floor ([method feet_on_floor]); where it does not (no floor drawn
## under the feet, or beyond the IK's camera distance), the take's own (PR S34-f §15, Lakeside 2026-11-30).
var _seat_surface := 0.0
var _seat_over_take := -1.0
var _seat_over_ik := -1.0
var _seat_ik_on := true
## The seat being sat on or left: the set (`SIT_SETS` key), the phase ("" standing, "down", "idle", "up",
## "measure"), and how far forward of the body's node the clip's own path starts or ends (Human-local metres,
## the depth the depiction asks for; 0: no slide).
var _seat_set := "chair"
var _seat_phase := ""
var _seat_depth := 0.0
## Whether the sitting-down clip has been entered since it was requested (until then the seated loop the state
## machine may still show from a measurement is not the transition's end).
var _seat_left_move := false
## Per set, measured once on this body in the seated loop's first frame: the hips joint's height in skeleton space
## and how far it stands above the body's own lowest seat vertex (`SeatContact`).
var _seat_hips: Dictionary = {}
var _seat_over: Dictionary = {}
## Each [method sit_on] and [method stand] call's number, and the number of the last stand: a sit whose number is no
## longer the last when its measurements end was overtaken, and is not drawn.
var _sit_gen := 0
var _stood_gen := -1
## Per set, measured with them: the body's reach on that take ([method seat_reach]).
var _seat_reach: Dictionary = {}
## "<set>@<surface mm>" -> the hips-over-seat as drawn with the feet grounded ([method _measure_seat_grounded]).
var _seat_grounded: Dictionary = {}
## The seat measurements of one look at one scale ("<look>@<scale>" -> { over, hips, grounded, busy }), shared by every
## body drawn with that look (S34-f C4): a hidden copy measures them when the look is first drawn
## ([method premeasure]), so the shown body never hides to measure. `busy` counts measurements under way.
static var _seat_cache := {}
## What decides this body's geometry: the scene and, for the stock bodies, the slot and the optional garments
## (colours do not change a vertex). Set by [method build] / [method build_character].
var _look := ""
## Whether the seat being sat on was `cut` for this body ([method seat_cut]): then it is also left in one frame.
var _seat_was_cut := false
## Emitted when a sitting-down or getting-up transition ends, with the body's horizontal offset from this node
## (world metres) at that moment: after getting up the body stands where the take's path left it, and the owner of
## the node moves the node there (the offset is then cleared).
signal seat_settled(phase: String, offset: Vector3)
## The imported GLB instance, held typed: `get_child(0)` is a bare Node and
## reaching through it for `.position` silently loses the type, which once
## failed compilation and degraded the whole scene.
var _inst: Node3D
var _body := Body.TOWN
## The ground speed each locomotion clip is placed at in the blend space. The town and reference bodies
## keep the measured constants above; a cast character brings its own, measured on its own body
## (`build_character`, step-26 §4.5).
var _walk_mps := WALK_CLIP_MPS
var _jog_mps := JOG_CLIP_MPS

## Blinking. The rig has no lid bones, so the lids close through the body
## mesh's `Blink` shape key (CharMorph's L3 Eyes_Closed, baked by
## `character_model.py`). Driven here rather than keyed in `Stand`, so a person
## blinks while walking as well as standing; each person's rhythm is their own.
var _face: MeshInstance3D
var _blink_idx := -1
var _blink_t := 0.0
var _blink_next := 3.0
var _blink_double := false
var _blink_rng := RandomNumberGenerator.new()
## Diagnostic: hold the lids at this weight (>= 0) instead of blinking.
var blink_hold := -1.0
## The shape key's weight at the bottom of a blink. Past 1.0 because the
## export pushes the iris 5 mm proud of the cornea (it rendered as a blank
## ball otherwise), and at 1.0 CharMorph's lids stopped just short of it:
## a closed eye with a slit of iris showing.
const BLINK_PEAK := 1.3


static func _tex(file: String, srgb: bool) -> Texture2D:
	var t := load(TEX + file) as Texture2D
	if t is CompressedTexture2D and not srgb:
		pass  # import flags carry the colour space; nothing to do at runtime
	return t


## Eyes and mouth are identical on everyone, so they are built once.
static func _shared() -> Dictionary:
	if not _mats.is_empty():
		return _mats
	var sclera := StandardMaterial3D.new()
	sclera.albedo_texture = _tex("sclera.jpg", true)
	sclera.roughness = 0.46
	_mats["sclera"] = sclera
	var iris := StandardMaterial3D.new()
	iris.albedo_texture = _tex("iris.jpg", true)
	# Not glossy: the iris sits *behind* the cornea, and the cornea's highlight
	# is not the iris's to carry.  At 0.12 a brown iris mirrored the sky and
	# rendered silver-grey at every portrait framing.
	# Matte and barely specular: in shade at 0.5 the sky's reflection turned
	# the iris grey-blue in the three-quarter portrait.
	iris.roughness = 0.85
	iris.metallic_specular = 0.15
	# The CC0 iris map is amber; the reference's eyes are warm brown, and at
	# chest-up framing the amber read as yellow-gold.
	iris.albedo_color = Color(0.58, 0.40, 0.28)
	_mats["iris"] = iris
	# The pupil is its own 64-face disc in the CC0 mesh, sharing the sclera's UV
	# island; textured with the sclera map it reads as a second white spot.
	# And it is matte.  At roughness 0.10 the near-black disc was a mirror and
	# reflected the sky, so every portrait showed silver-grey eyes over a brown
	# iris.  It cannot simply be hidden: the iris mesh is a ring, and without
	# the disc the white sclera shows through its centre.
	var pupil := StandardMaterial3D.new()
	pupil.albedo_color = Color(0.03, 0.025, 0.02)
	pupil.roughness = 0.7
	_mats["pupil"] = pupil
	var mouth := StandardMaterial3D.new()
	mouth.albedo_texture = _tex("mouth.jpg", true)
	mouth.roughness = 0.35
	_mats["mouth"] = mouth
	return _mats


## There is exactly one CC0 skin texture set, so a crowd built from it is a
## crowd of one person in different shirts. A per-instance albedo tint buys back
## some of that range: the map keeps all the photographic detail and the tint
## shifts its tone. It is a real limitation of a one-character asset, not a
## finished solution -- a second body texture set is the actual fix, and
## `docs/HUMANOID_PROFILE.md` records what person #2 would cost.
static func _skin(bc: String, nm: String, rough: String, tint: Color) -> StandardMaterial3D:
	var m := StandardMaterial3D.new()
	m.albedo_texture = _tex(bc, true)
	m.albedo_color = tint
	m.normal_enabled = true
	m.normal_texture = _tex(nm, false)
	m.normal_scale = 0.8
	# Matte, not wet. The CC0 roughness map runs glossy across the T-zone, and
	# with the default specular every preview showed a wet sheen on the
	# forehead, nose and chin where the reference's skin is matte with a soft
	# glow. A constant, fairly rough surface and a low specular level give
	# skin's broad, dim highlight instead of a lacquer's. (`rough` is kept in
	# the signature: the map is still the right input once a material model
	# with a separate sheen lobe is used.)
	m.roughness = 0.66
	m.metallic = 0.0
	m.metallic_specular = 0.30
	# MakeHuman-family skins are diffuse-dominant and read waxy in Forward+
	# without subsurface scattering. Stronger than before, and with warm
	# transmittance, for the reference's "visible subsurface warmth at the ear,
	# the nose and the jaw edge where light passes through".
	m.subsurf_scatter_enabled = true
	m.subsurf_scatter_strength = 0.45
	m.subsurf_scatter_skin_mode = true
	m.subsurf_scatter_transmittance_enabled = true
	m.subsurf_scatter_transmittance_color = Color(0.95, 0.42, 0.28)
	m.subsurf_scatter_transmittance_depth = 0.12
	m.subsurf_scatter_transmittance_boost = 0.25
	return m


## The card atlas carries coverage in its alpha, which StandardMaterial3D cannot
## sample separately -- see shaders/hair_card.gdshader.
##
## One file feeds both slots. It is the strand atlas built by
## `tools/blender/hair_atlas.py --alphas` (since preview 4, cut from OwlishMedia's CC0
## strand maps; see presentation/mineworld-default/LICENSES/): eight columns of
## fine strands with transparent gaps,
## for the groomed cards of `tools/blender/hair_groom.py`. The previous atlas drew a
## dozen thick bars per lock, and a head of them read as stripes.
static func _hair(tint: Color, flip_back := true) -> ShaderMaterial:
	var m := ShaderMaterial.new()
	m.shader = Mats.shader("res://shaders/hair_card.gdshader")
	var atlas := _tex("hair_strands.png", true)
	m.set_shader_parameter("tex_diffuse", atlas)
	m.set_shader_parameter("tex_opacity", atlas)
	m.set_shader_parameter("tint", tint)
	# lower than preview 3's 1.45/1.35/1.20: with the CC0 strands and lit
	# back faces, sunlit loose locks read near-blonde
	m.set_shader_parameter("highlight", Color(tint.r * 1.30, tint.g * 1.20, tint.b * 1.08))
	m.set_shader_parameter("cutoff", 0.30)
	m.set_shader_parameter("roughness_v", 0.55)
	# The CC0 strand sheets carry brighter shading than our procedural atlas
	# (most strands near 1.0), and at gain 1.0 nearly every pixel took the
	# highlight colour: the hair read ginger. 0.72 keeps the caramel for the
	# brightest strands only.
	m.set_shader_parameter("diffuse_gain", 0.72)
	m.set_shader_parameter("root_shade", 0.72)
	m.set_shader_parameter("flip_back", flip_back)
	return m


static func _cloth(c: Color, rough: float) -> StandardMaterial3D:
	var m := StandardMaterial3D.new()
	m.albedo_color = c
	m.roughness = rough
	m.metallic = 0.0
	m.normal_enabled = true
	m.normal_texture = _tex("fabric_n.jpg", false)
	# Fine and faint: a weave hint at conversation distance, not a quilted
	# pattern. The garment UVs are near 1:1 with metres, so the tiling is high.
	m.normal_scale = 0.12
	m.uv1_scale = Vector3(14, 14, 1)
	return m


## A printed garment: the albedo carries the artwork, so the tiling weave normal
## that `_cloth` applies would fight it and the UV scale must stay at 1:1.
## `tile` repeats a seamless material (denim) across a planar UV in metres.
static func _printed(file: String, tint: Color, rough: float, tile := 1.0) -> StandardMaterial3D:
	var m := StandardMaterial3D.new()
	m.albedo_texture = _tex(file, true)
	m.albedo_color = tint
	m.roughness = rough
	m.metallic = 0.0
	m.uv1_scale = Vector3(tile, tile, 1)
	return m


## The generated body's one material: its own texture, our surface response.
## Diagnostic for the hairline flecks (CHARACTER_ROUTE_D_PLUS.md §8.4): the
## imported material is glTF's default dielectric at roughness 0.5.
static func _meshy(src: Material) -> Material:
	var m := (src as StandardMaterial3D).duplicate() as StandardMaterial3D
	print("human.gd: MW_Meshy imported roughness %.2f metallic %.2f specular %.2f" % [
		m.roughness, m.metallic, m.metallic_specular])
	m.roughness = 0.9
	m.metallic = 0.0
	m.metallic_specular = 0.25
	return m


## Shoes get no weave -- leather is not fabric, and the tiled normal read as
## camouflage on a foot-sized surface.
static func _plain(c: Color, rough: float, spec := 0.5) -> StandardMaterial3D:
	var m := StandardMaterial3D.new()
	m.albedo_color = c
	m.roughness = rough
	m.metallic = 0.0
	m.specular_mode = BaseMaterial3D.SPECULAR_SCHLICK_GGX
	m.roughness = rough
	m.albedo_color = c
	m.metallic_specular = spec
	return m


## Colours come from `npc.gd`'s palettes so the crowd still reads as one town;
## `shoe` tints the foot surface, which is where upstream put the shoes.
## `hoodie` and `pack` are optional: pass a transparent colour for a person who
## is not wearing them. Only the reference character does, for now.
static func build(height_m: float, skin: Color, hair: Color,
		top: Color, legs: Color, shoe: Color,
		hoodie := Color(0, 0, 0, 0), pack := Color(0, 0, 0, 0), body := Body.TOWN) -> Human:
	if not _scenes.has(body):
		_scenes[body] = load(SRC_D if body == Body.REFERENCE else SRC) as PackedScene
	var h := Human.new()
	h.name = "Human"
	var inst := (_scenes[body] as PackedScene).instantiate() as Node3D
	h.add_child(inst)
	h._inst = inst
	h._body = body
	h._look = "stock:%d:hoodie%d:pack%d" % [body, int(hoodie.a > 0.0), int(pack.a > 0.0)]
	h.scale = Vector3.ONE * (height_m / CANONICAL_HEIGHT)

	h.skeleton = inst.find_children("*", "Skeleton3D", true, false)[0] as Skeleton3D
	var m := _shared()
	# Bound by the GLB's own material names rather than by surface index, so
	# re-running the bake with a different surface order cannot silently paint
	# the shirt with skin. `tools/character_bake.py` carries the names through.
	var by_name := {
		"MW_Body": _skin("body_bc.jpg", "body_n.jpg", "body_rough.jpg", skin),
		"MW_Face": _skin("face_bc.jpg", "face_n.jpg", "face_rough.jpg", skin),
		"MW_Mouth": m["mouth"],
		"MW_Sclera": m["sclera"], "MW_Iris": m["iris"], "MW_Pupil": m["pupil"],
		# the mountain-and-slogan print is the one unique object on the
		# character, so the tee's albedo is artwork rather than a flat colour
		"MW_Tee": _printed("tee_bc.jpg", top, 0.82),
		# the ribbed crew neck, a darker maroon-brown band than the tee body
		"MW_TeeRib": _cloth(Color(top.r * 0.46, top.g * 0.30, top.b * 0.27), 0.9),
		"MW_Jeans": _printed("denim_bc.jpg", legs, 0.86, 2.0),
		"MW_Denim_Trim": _printed("denim_bc.jpg", legs.darkened(0.10), 0.84, 2.0),
		"MW_Hoodie": _cloth(hoodie, 0.86),
		# the zip tape is a lighter woven strip, not metal: the teeth are below
		# the resolution this character is ever seen at
		"MW_Zip": _plain(Color(0.66, 0.64, 0.60), 0.55),
		"MW_Cord": _plain(Color(0.88, 0.84, 0.74), 0.72),
		"MW_Shoe": _plain(shoe, 0.55), "MW_Sole": _plain(shoe.darkened(0.35), 0.72),
		# the rucksack: grey-green canvas, grey-green webbing over a dark navy
		# lower section with a visible adjuster, as the reference shows
		"MW_Pack": _cloth(pack, 0.92),
		# the padded straps are the bag's own canvas; lightened, they read
		# slate-blue in the sky light of the chest-up frames
		"MW_Webbing": _cloth(pack, 0.88),
		"MW_StrapLow": _plain(Color(0.10, 0.11, 0.14), 0.80),
		"MW_Buckle": _plain(Color(0.16, 0.16, 0.15), 0.42, 0.35),
		"MW_Hair": _hair(hair),
		# darker and cooler than the hair, as the reference's brows are
		"MW_Brow": _hair(hair.darkened(0.42), false),
		# The opaque shell under the cards; alpha-scissored hair always leaks and
		# this is what stops scalp showing between strands. Only slightly darker
		# than the strands: at 45% darker its edge read as a black headband
		# across the forehead wherever the cards were thin.
		# 8% darker, not 18%: under the CC0 strands' wider gaps the darker cap
		# showed through as dark patches on the crown.
		"MW_HairCap": _plain(hair.darkened(0.08), 0.68),
	}
	for mi: MeshInstance3D in h.skeleton.find_children("*", "MeshInstance3D", true, false):
		if mi.name == "Hoodie" and hoodie.a <= 0.0:
			mi.visible = false
			continue
		if mi.name == "Pack" and pack.a <= 0.0:
			mi.visible = false
			continue
		for i in mi.mesh.get_surface_count():
			var src := mi.mesh.surface_get_material(i)
			var key := (src.resource_name if src else "").trim_suffix(".001")
			if by_name.has(key):
				mi.set_surface_override_material(i, by_name[key])
			elif key == MESHY_MATERIAL:
				# The generated body carries its own baked base colour; the
				# palette arguments do not apply to it. Its surface response is
				# ours: hair, skin and cotton are all rough and barely specular.
				mi.set_surface_override_material(i, _meshy(src))
			else:
				push_warning("human.gd: no material for surface '%s'" % key)
		if mi.name == "Body" and mi.find_blend_shape_by_name("Blink") >= 0:
			h._face = mi
			h._blink_idx = mi.find_blend_shape_by_name("Blink")
		# The hair is alpha-scissored and self-shadows badly at grazing angles.
		if mi.name == "Hair":
			mi.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_DOUBLE_SIDED

	# Layered after the AnimationTree; see posture.gd for why it exists. The
	# reference character also holds her backpack strap, which is a pose and not
	# a prop: the hand has to be on the webbing, so it is solved and locked.
	h._posture = Posture.holding_strap(body) if pack.a > 0.0 else Posture.natural_stance()
	h.skeleton.add_child(h._posture)
	h._stand_on_soles(inst)

	h._build_tree(inst, pack.a > 0.0, body)
	return h


## A cast character, built from its manifest: `presentation/<pack>/3D/characters/cast/<id>/character.yaml`
## (step-26 §4.5, `ARC-93`), already read and checked by `SliceCast.body_for`. Nothing here is per person:
##
## - its own scene, **authored at its true stature and drawn at instance scale 1** (`SD-S26-3`). The
##   caller's height does not stretch it; the manifest's `stature_m` is the person's height.
## - its one material (`material`, `MW_Cast` from the pipeline) keeps its own baked base colour and takes
##   the manifest's `surface` response, exactly as `_meshy` gives the reference body its own.
## - the natural stance (`Posture.natural_stance`): no strap, no grip (`grip` is null for every cast member).
## - the clips placed at the manifest's `clips` speeds, measured on this body (`tools/measure_stride.gd`).
##
## The town and reference bodies are untouched by this path: they keep `build`, their constants and their
## cache entries (keyed by `Body`; a cast body's are keyed by its scene path).
static func build_character(m: Dictionary) -> Human:
	var path := String(m["scene"])
	if not _scenes.has(path):
		_scenes[path] = load(path) as PackedScene
	var h := Human.new()
	h.name = "Human"
	var inst := (_scenes[path] as PackedScene).instantiate() as Node3D
	h.add_child(inst)
	h._inst = inst
	h._body = Body.TOWN
	h._look = path
	h.scale = Vector3.ONE
	var clips: Dictionary = m["clips"]
	h._walk_mps = float(clips["walk_mps"])
	h._jog_mps = float(clips["jog_mps"])
	h.skeleton = inst.find_children("*", "Skeleton3D", true, false)[0] as Skeleton3D
	var material := String(m["material"])
	var surface: Variant = m.get("surface")
	for mi: MeshInstance3D in h.skeleton.find_children("*", "MeshInstance3D", true, false):
		for i in mi.mesh.get_surface_count():
			var src := mi.mesh.surface_get_material(i)
			if src is StandardMaterial3D and src.resource_name == material:
				mi.set_surface_override_material(i, _cast_surface(src, surface))
			else:
				push_warning("human.gd: %s: no material for surface '%s'" % [
					m.get("id", path), src.resource_name if src else ""])
	h._posture = Posture.natural_stance()
	h.skeleton.add_child(h._posture)
	h._stand_on_soles(inst)
	h._build_tree(inst, false, Body.TOWN, path)
	return h


## Whether the body's contact data was measured from its own skin: false when its skin did not read back
## whole (`SkinArrays`), and the body then stands on its scene origin with no sole and no contact.
func contact_measured() -> bool:
	return _ground != null and _ground.measured


## Whether the foot grounding acts and both feet's rays meet a drawn floor this frame (true without foot grounding:
## then nothing depends on the floor).
func feet_on_floor() -> bool:
	if _feet == null or not _feet.enabled:
		return true
	return _feet.near and bool(_feet.feet["left"]["hit"]) and bool(_feet.feet["right"]["hit"])


## Whether the body is within the foot grounding's camera distance (`ik_distance_m`), or has no foot grounding: where
## a probe judges the drawn feet. False only for a body the IK stands down for by distance.
func feet_near() -> bool:
	return _feet == null or _feet.near


## The seat set being played or held ("chair" or "stool"; meaningful while sitting).
func seat_set() -> String:
	return _seat_set


## The foot grounding's state, for a probe's line: "ik off", or whether the IK acts ("near") or stands down beyond
## the camera distance ("far"), with the ground under each foot in the body's floor frame (mm).
func ik_state() -> String:
	if _feet == null or not _feet.enabled:
		return "ik off"
	var ground := []
	for side: String in ["left", "right"]:
		var f: Dictionary = _feet.feet[side]
		ground.append("%+.0f mm" % (float(f["y"]) * 1000.0) if f["hit"] else "no floor")
	return "ik %s, ground under the feet L %s R %s" % ["near" if _feet.near else "far", ground[0], ground[1]]


## The body's ground contact, from its own geometry (`ground_contact.gd`, PR S26-c-ground): the scene
## instance is raised by its rest sole's depth (the cast exports' soles are at y = -0.0177, pipeline
## standard G-4), and a `GroundContact` modifier, after `Posture`, keeps the lowest sole on the floor
## through every clip. Every body takes the same path; nothing here is per person.
func _stand_on_soles(inst: Node3D) -> void:
	var chain := Transform3D.IDENTITY
	var n: Node = skeleton
	while n != inst and n != null:
		chain = (n as Node3D).transform * chain
		n = n.get_parent()
	_ground = GroundContact.for_body(skeleton, inst.scene_file_path, chain)
	_ground.floor_node = self
	skeleton.add_child(_ground)
	inst.position.y = -_ground.sole_y
	if foot_grounding:
		_feet = FootGrounding.for_body(self, skeleton, _ground)


## A cast body's material: its own baked texture, the manifest's surface response (rough and barely
## specular by default, the values `_meshy` gives the reference body).
static func _cast_surface(src: StandardMaterial3D, surface: Variant) -> StandardMaterial3D:
	var s: Dictionary = surface if typeof(surface) == TYPE_DICTIONARY else {}
	var m := src.duplicate() as StandardMaterial3D
	m.roughness = float(s.get("roughness", 0.9))
	m.metallic = 0.0
	m.metallic_specular = float(s.get("specular", 0.25))
	return m


## `lib_key` names the clip library's cache entry: the `Body` for the town and reference bodies, the scene
## path for a cast character.
func _build_tree(inst: Node, _grip: bool, body: Body, lib_key: Variant = null) -> void:
	if lib_key == null:
		lib_key = body
	if not _libs.has(lib_key):
		var clips := (load(CLIPS) as PackedScene).instantiate()
		var ap := clips.find_children("*", "AnimationPlayer", true, false)[0] as AnimationPlayer
		# duplicated because the imported library is shared and read-only, and
		# a clip of our own has to go into it
		var lib := ap.get_animation_library(ap.get_animation_library_list()[0]).duplicate()
		# the recorded standing loop; the protagonist's strap grip is `Posture`'s additive layer on her left arm
		lib.add_animation("Stand", _stand_clip())
		# the recorded sitting clips, `<set>_<clip>`
		for kind: String in SIT_SETS:
			var clips_of := _sit_clips(kind)
			for clip: String in clips_of:
				lib.add_animation("%s_%s" % [kind, clip], clips_of[clip])
		clips.queue_free()
		_libs[lib_key] = lib

	var player := AnimationPlayer.new()
	player.name = "AnimationPlayer"
	inst.add_child(player)
	player.add_animation_library("", _libs[lib_key])
	player.root_node = player.get_path_to(skeleton)

	# Idle -> Walk -> Jog on one axis, driven by measured ground speed. Root
	# motion stays off: the controller and the NPC paths move the body, exactly
	# as they did with the mannequin.
	var space := AnimationNodeBlendSpace1D.new()
	space.min_space = 0.0
	space.max_space = _jog_mps
	# Without this the two locomotion clips run on their own clocks (1.333 s and
	# 0.933 s), so a blend of them averages two footfall patterns that are out of
	# phase. The legs stop reaching and the feet skate -- measured at 49% of body
	# speed before this line existed.
	space.sync = true
	# Each clip sits at the speed it was authored for. That is what makes the
	# cadence distance-driven with no tuning constant: between two blend points
	# the blended stride interpolates exactly as the blend position does, so
	# playing at rate 1.0 covers exactly the ground the body is covering. Put a
	# clip at the wrong position and the whole band skates.
	# Standing is the recorded idle (`stand_lib.glb`), not the UAL library's `Idle`: that one is authored
	# for an action game -- feet wide, arms held clear, head back -- and the operator called it stiff.
	for pair in [["Stand", 0.0], ["Walk", _walk_mps], ["Jog_Fwd", _jog_mps]]:
		var n := AnimationNodeAnimation.new()
		n.animation = pair[0]
		n.resource_name = pair[0]
		space.add_blend_point(n, pair[1], -1, pair[0])

	var scaler := AnimationNodeTimeScale.new()
	var move := AnimationNodeBlendTree.new()
	move.add_node("Locomotion", space, Vector2(0, 0))
	move.add_node("Rate", scaler, Vector2(300, 0))
	move.connect_node("Rate", 0, "Locomotion")
	move.connect_node("output", 0, "Rate")

	# Sitting is a state of the tree, not a correction applied to its output: the AnimationTree writes every
	# bone after a SkeletonModifier3D, so an override there is silently discarded (measured: a thigh euler of
	# (0, 0, -180) where (82, 0, -4) had been set). The engine's own state machine plays the recorded clips
	# (SD-34f-2): per set, `<set>_down` -> `<set>_idle` at the clip's end, `<set>_idle` -> `<set>_up` on request,
	# `<set>_up` -> `move` at the clip's end; `move` <-> `<set>_idle` directly for a seat taken or left without
	# a transition (a person first seen seated, the probes).
	var machine := AnimationNodeStateMachine.new()
	machine.add_node("move", move, Vector2(0, 0))
	var row := 1
	for kind: String in SIT_SETS:
		for pair in [["down", "SitDown"], ["idle", "SitIdle"], ["up", "StandUp"]]:
			var n := AnimationNodeAnimation.new()
			n.animation = "%s_%s" % [kind, pair[1]]
			machine.add_node("%s_%s" % [kind, pair[0]], n, Vector2(300 * row, 200 * (["down", "idle", "up"].find(pair[0]))))
		_seat_transition(machine, "move", kind + "_down", false)
		_seat_transition(machine, kind + "_down", kind + "_idle", true)
		_seat_transition(machine, kind + "_idle", kind + "_up", false)
		_seat_transition(machine, kind + "_up", "move", true)
		_seat_transition(machine, "move", kind + "_idle", false, 0.0)
		_seat_transition(machine, kind + "_idle", "move", false, 0.0)
		row += 1
	_seat_transition(machine, "Start", "move", false, 0.0)

	_tree = AnimationTree.new()
	_tree.name = "AnimationTree"
	_tree.tree_root = machine
	# The node has to be in the tree before either path can be resolved.
	inst.add_child(_tree)
	_tree.anim_player = _tree.get_path_to(player)
	_tree.active = true
	set_gait(0.0)


## One transition of the seat state machine: `at_end` advances by itself when the clip ends (a transition clip
## into the state it leads to); otherwise it is travelled on request.
static func _seat_transition(machine: AnimationNodeStateMachine, from: String, to: String, at_end: bool,
		xfade := SEAT_XFADE_S) -> void:
	var t := AnimationNodeStateMachineTransition.new()
	t.xfade_time = xfade
	if at_end:
		t.switch_mode = AnimationNodeStateMachineTransition.SWITCH_MODE_AT_END
		t.advance_mode = AnimationNodeStateMachineTransition.ADVANCE_MODE_AUTO
	else:
		t.advance_mode = AnimationNodeStateMachineTransition.ADVANCE_MODE_ENABLED
	machine.add_transition(from, to, t)


## Set -> {clip name -> Animation}, and set -> the parsed sidecar.
static var _sit_anims: Dictionary = {}
static var _sit_data: Dictionary = {}


## A set's recorded clips (`SIT_SETS`), retargeted by the import like every clip. The seated loop loops; the two
## transitions play once.
static func _sit_clips(kind: String) -> Dictionary:
	if not _sit_anims.has(kind):
		var scene := (load(SIT_SETS[kind]) as PackedScene).instantiate()
		var ap := scene.find_children("*", "AnimationPlayer", true, false)[0] as AnimationPlayer
		var lib := ap.get_animation_library(ap.get_animation_library_list()[0])
		var out := {}
		for clip: String in SIT_CLIPS:
			var a := (lib.get_animation(clip) as Animation).duplicate()
			a.loop_mode = Animation.LOOP_LINEAR if clip == "SitIdle" else Animation.LOOP_NONE
			out[clip] = a
		scene.queue_free()
		_sit_anims[kind] = out
	return _sit_anims[kind]


## A set's sidecar (`clip_from_bvh.py`): the take's rest and seated hips heights, and per transition its hips path.
static func sit_data(kind: String) -> Dictionary:
	if not _sit_data.has(kind):
		var path: String = (SIT_SETS[kind] as String).get_basename() + ".json"
		var parsed: Variant = JSON.parse_string(FileAccess.get_file_as_string(path))
		_sit_data[kind] = parsed if typeof(parsed) == TYPE_DICTIONARY else {}
		if _sit_data[kind].is_empty():
			push_error("human.gd: no sidecar at %s" % path)
	return _sit_data[kind]


static func euler_q(e: Vector3) -> Quaternion:
	return Quaternion(Basis.from_euler(Vector3(
		deg_to_rad(e.x), deg_to_rad(e.y), deg_to_rad(e.z))))


## The gripping arm, as rest-relative eulers, solved (by the since-deleted `tools/stand_pose.gd -- grip`, PR
## S26-c-pose keeps the recorded values) inside the old procedural stand: the strap rides the chest, so a grip solved
## against the old spine does not land on it here.
## Knuckle 0.3 mm from the strap; the elbow hangs 216 mm below the shoulder and
## 87 mm out, a little behind the side -- with this forearm a hand on the strap
## at chest height cannot have its elbow in front, and the reference's is down
## at her side.
const GRIP_UPPER := Vector3(62.8, 57.2, 39.4)
const GRIP_LOWER := Vector3(109.0, -16.9, -23.7)
## The same arm solved on the `REFERENCE` body by `tools/stand_pose.gd -- grip
## reference`. Its arms are ~20 % longer and its strap rides higher and further
## out (docs/references/CHARACTER_ROUTE_D_PLUS.md §8), so the town body's angles
## do not land on its strap.
## The wrist is solved too: turned up, so the knuckles sit on the webbing above
## it and the elbow can hang at her side.
## Re-solved 2026-10-07 for the strap point at y 1.36, on the padded strap where
## it lies on top of the hoodie's shoulder (§8.7): knuckle 0.1 mm from the
## target, wrist below it and in front of the cloth, elbow 255 mm below the
## shoulder, 87 mm out.
const GRIP_UPPER_D := Vector3(73.0, 31.6, 8.0)
const GRIP_LOWER_D := Vector3(139.2, 41.3, 19.1)
const GRIP_HAND_D := Vector3(63.5, 3.8, 71.0)


## The gripping arm's rest-relative eulers for a body: [upper, lower], plus the
## hand where the grip needs the wrist.
static func grip_angles(body: Body) -> Array[Vector3]:
	if body == Body.REFERENCE:
		return [GRIP_UPPER_D, GRIP_LOWER_D, GRIP_HAND_D]
	return [GRIP_UPPER, GRIP_LOWER]


## The standing loop, the recorded idle (`STAND_LIB`). One clip for every body: the import retargets it onto the
## humanoid profile, so it plays on any body the bone map covers, cast, protagonist and town alike.
static var _stand: Animation


static func _stand_clip() -> Animation:
	if _stand == null:
		var scene := (load(STAND_LIB) as PackedScene).instantiate()
		var ap := scene.find_children("*", "AnimationPlayer", true, false)[0] as AnimationPlayer
		var lib := ap.get_animation_library(ap.get_animation_library_list()[0])
		_stand = (lib.get_animation("Stand") as Animation).duplicate()
		_stand.loop_mode = Animation.LOOP_LINEAR
		scene.queue_free()
	return _stand


## Drive the body from a ground speed measured elsewhere -- the same contract the
## capsule mannequin had, so `npc.gd` and `player.gd` did not have to change.
## The cadence rule, stated so it is testable: **animation phase advances with
## distance travelled, never with wall-clock time.** Standing still advances no
## phase; walking twice as fast takes steps twice as often, of the same length.
##
## The implementation falls out of putting each clip at its measured speed. A
## body scaled to `s` covers `s` times the ground per cycle, so the blend
## position is the speed expressed in the clip's own (unscaled) units, and the
## playback rate is then exactly 1.0. Above the fastest clip there is nothing
## left to blend toward, so the rate takes over.
func set_gait(speed_mps: float) -> void:
	if _tree == null:
		return
	var s := maxf(scale.y, 0.01)
	var want := maxf(speed_mps, 0.0) / s
	_speed = speed_mps

	# Below walking pace the blend is idle-to-walk, which scales the stride
	# amplitude with the blend weight -- speed and stride rise together, so the
	# clip plays at its own rate. Above it, the band is pinned to a single clip
	# and the rate carries the speed: cross-fading walk into jog blends two
	# different cadences and shortens the stride even with sync on, which is
	# skating by another route.
	var blend := want
	var rate := 1.0
	if want > _walk_mps:
		var jog := want >= (_walk_mps + _jog_mps) * 0.5
		blend = _jog_mps if jog else _walk_mps
		rate = want / blend
	_tree.set("parameters/move/Locomotion/blend_position", blend)
	_tree.set("parameters/move/Rate/scale", rate)
	if _ground:
		# standing and walking, a foot is always on the floor: hold it there; a jog leaves the floor on purpose
		_ground.pin = 1.0 - smoothstep(_walk_mps, _jog_mps, blend)
	if _feet:
		_feet.body_speed = maxf(speed_mps, 0.0)
	if _posture:
		_posture.tweak_weight = clampf(blend / _walk_mps, 0.0, 1.0)
		if _body == Body.REFERENCE:
			# lets go of the strap as she sets off; see Posture.grip_weight
			_posture.grip_weight = 1.0 - smoothstep(0.0, 0.5 * _walk_mps, blend)


## World position of a foot. Used by `--drive` to measure foot sliding directly
## rather than inferring it from the numbers that were supposed to prevent it.
func foot_position(left: bool) -> Vector3:
	var i := skeleton.find_bone("LeftFoot" if left else "RightFoot")
	if i < 0:
		return global_position
	return skeleton.global_transform * skeleton.get_bone_global_pose(i).origin


## Play one clip straight, bypassing the blend space. Diagnostic only: playing
## `A_TPose` is how you tell a broken retarget from a clip you simply dislike.
func debug_clip(clip: String) -> void:
	if _tree:
		_tree.active = false
	var ap := _player()
	if ap:
		ap.play(clip)


func _player() -> AnimationPlayer:
	for c in get_child(0).get_children():
		if c is AnimationPlayer:
			return c
	return null


## Sit with the `Hips` joint `seat_y` high, at once (the seated loop of the set whose take sits that high; no
## transition). The pose sheet and the preview use it; a seat surface goes through [method sit_on].
func sit(seat_y := 0.45) -> void:
	_seat_set = _set_for_hips(seat_y)
	_enter_seat()
	_seat_over_take = -1.0
	_seat_over_ik = -1.0
	_seat_y = seat_y
	_seat_phase = "idle"
	_seat_depth = 0.0
	_play("%s_idle" % _seat_set, true)
	if is_inside_tree():
		_settle_seat()


## Sit with the body's own seat (its lowest buttock or thigh vertex, `SeatContact`) on a surface `surface_y` high,
## in the body's parent's frame (S33-f; S34-f SD-34f-2). The body's node stands at the pelvis point, facing the
## seat's facing. `animate`: the recorded `SitDown` plays, the body starting `depth_m` in front of the node (where
## the person stood, the sit point's `at`) and following the take's own path to the seat; otherwise the seated loop
## starts at once. Awaitable; returns the hips-over-seat height used, or -1 when it could not be measured (then the
## joint is at `surface_y`).
##
## Fit, never author (I-34f-7): the clip is moved, never posed. The pelvis is offset vertically so the body's own
## seat vertex lands on the surface (blended in step with the take's own pelvis descent), the take's horizontal path
## is scaled to the depth, and nothing else.
func sit_on(surface_y: float, animate := false, depth_m := 0.0) -> float:
	if not is_inside_tree() or _tree == null:
		sit(surface_y)
		return -1.0
	# a hidden copy of this look may be measuring it ([method premeasure]): wait for it rather than hide this body
	# Meanwhile a body about to sit down stands where the clip will start (the sit point, `depth_m` in front of the
	# node); one to be placed seated at once is not drawn standing in the seat.
	var entry := _bind_seat_cache()
	# a stand asked for while this sit is still measuring cancels it ([method stand]): checked after every wait
	_sit_gen += 1
	var gen := _sit_gen
	if int(entry["busy"]) > 0:
		var shown := _inst.visible
		if animate:
			_inst.position = Vector3(0.0, -_ground.sole_y if _ground else 0.0, depth_m / maxf(scale.y, 0.01))
		else:
			_inst.visible = false
		for i in PREMEASURE_WAIT_FRAMES:
			if int(entry["busy"]) <= 0:
				break
			await get_tree().process_frame
		_inst.visible = shown
	_enter_seat()
	# every set first: the set a seat takes is chosen by this body's reach on each ([method _set_for_surface])
	for kind: String in SIT_SETS:
		await _measure_seat(kind)
	var over := await _measure_seat(_set_for_surface(surface_y))
	_seat_surface = surface_y
	_seat_over_take = over
	# a seat this body's legs do not reach from is `cut` whatever the clips do: no grounded measurement (the IK could
	# only pull the hanging legs, and the pelvis with them, down) and no clip measurement
	var reached := not seat_unreached(surface_y)
	if reached and over > 0.0 and _feet != null:
		over = await _measure_seat_grounded(surface_y, over)
	_seat_over_ik = over
	_seat_ik_on = true
	if reached and over > 0.0:
		await _measure_seat_flexion(surface_y, over)
	# a seat where the played clips would bend this body's hip past its range is `cut` for it: taken in one frame, no
	# clip played through it ([method seat_cut])
	_seat_was_cut = seat_cut(surface_y)
	if gen != _sit_gen:
		# stood up (or sat elsewhere) while this sit was measuring: it is not drawn (I-34f-2)
		if _stood_gen == _sit_gen:
			_leave_seat()
			_play("move", true)
		return -1.0
	if _seat_was_cut:
		animate = false
	_seat_y = surface_y + (over if over > 0.0 else 0.0)
	_seat_ik_on = true
	_seat_depth = depth_m / maxf(scale.y, 0.01) if animate else 0.0
	if animate:
		_seat_phase = "down"
		_seat_left_move = false
		_play("%s_down" % _seat_set, false)
	else:
		_seat_phase = "idle"
		_play("%s_idle" % _seat_set, true)
		_fit_seat()
	return over


## Awaitable: until the seated pose has settled after [method sit_on] -- the tree, the pelvis offset and the foot
## grounding's IK, which ramps in over some frames and lifts the thighs as it does -- by the rule
## [method _measure_seat_grounded] uses: the body's lowest seat vertex unchanged (0.5 mm) over two frames running,
## after at least ten frames and at most forty. A check of the seated contact reads it after this, not at once.
func seat_settled_pose() -> void:
	var low := INF
	var calm := 0
	for k in 40:
		await skeleton.skeleton_updated
		var now := SeatContact.lowest(self)
		calm = calm + 1 if absf(now - low) < 0.0005 else 0
		low = now
		if k >= 9 and calm >= 2:
			return


## Stand again after sitting. `animate`: the recorded `StandUp` plays and the body follows the take's path out to
## `depth_m` in front of the node; at its end [signal seat_settled] reports where the body stands. Otherwise the
## body stands at once on the node.
func stand(animate := false, depth_m := 0.0) -> void:
	# a sit still measuring ([method sit_on]) is cancelled: it must not seat the body after this
	_sit_gen += 1
	_stood_gen = _sit_gen
	if not _sitting:
		return
	if animate and _tree != null and _seat_phase in ["idle", "down"] and not _seat_was_cut:
		_seat_depth = depth_m / maxf(scale.y, 0.01)
		_seat_phase = "up"
		_play("%s_up" % _seat_set, false)
		return
	_leave_seat()
	_play("move", true)
	if animate and _seat_was_cut:
		# a cut seat is left in one frame; a caller that asked for the clip still hears that standing ended
		seat_settled.emit("up", Vector3.ZERO)


## The most hip flexion, degrees (the higher side), this body reaches over the recorded clips played onto a seat
## surface `surface_y` high with the fit applied ([method _measure_seat_flexion]), or -INF while that seat has not been
## measured for this look.
func seat_flexion(surface_y: float) -> float:
	var flex: Dictionary = _bind_seat_cache()["flex"]
	var key := _seat_key(surface_y)
	return float(flex.get(key, -INF))


## While this body measures itself hidden on a seat ([method _measure_seat_grounded], [method _measure_seat_flexion]):
## its feet stand on the floor node's own level plane at any camera distance (`FootGrounding.reference_floor`), the
## surroundings the seat gate measures in, so a look's measurement of a seat is one number wherever it is taken.
func _reference_floor(on: bool) -> void:
	if _feet != null:
		_feet.reference_floor = on


## Whether a seat surface `surface_y` metres high is `cut` for this body (coordinator decision (iii), 2026-11-30, the
## reading of the operator's h3 ruling; PR S34-f §5.4, §15): the recorded clips, played onto this seat with the fit
## applied, would bend this body's hip past the cited range's end (`JointAngles.ranges()`, `hip_flexion` max; AAOS
## 120°). A cut seat is taken in one frame -- the seated loop at once, no recorded transition played through it -- as
## §5.4's chair `cut` already is; the seat itself stays the server's. Unmeasured: not cut. No bound is set here.
##
## Also `cut` (coordinator decision D-s4-1, 2026-11-30): a seat this body's legs reach the floor from on neither take
## ([method seat_unreached]) -- its seated feet would hang over the floor.
func seat_cut(surface_y: float) -> bool:
	if seat_unreached(surface_y):
		return true
	var bound: Array = JointAngles.ranges().get("hip_flexion", [])
	return bound.size() == 2 and seat_flexion(surface_y) > float(bound[1])


## This body's reach on the seat set `kind` (metres), or -1 while that set is not measured on it: the seat height
## from which the take's own seated pose, on this body's legs, just stands the soles on the floor -- the height of
## the body's lowest seat vertex (`SeatContact`) over its lowest sole (`GroundContact`'s support points) in the
## take's seated loop, IK off ([method _measure_seat]). Both takes rest the feet on the floor
## ([constant SIT_FEET_ON_FLOOR]); on a seat higher than the reach the feet hang by the difference, on a lower one the
## foot grounding raises them (`DEP-144`, fit (c) and (d)).
func seat_reach(kind: String) -> float:
	_bind_seat_cache()
	return float(_seat_reach.get(kind, -1.0))


## Whether this body's legs reach the floor from a seat `surface_y` high on no seat set (D-s4-1): every set measured
## and every reach below the seat. Unmeasured: false.
func seat_unreached(surface_y: float) -> bool:
	_bind_seat_cache()
	if _seat_reach.size() < SIT_SETS.size():
		return false
	for kind: String in SIT_SETS:
		if float(_seat_reach[kind]) < 0.0 or float(_seat_reach[kind]) >= surface_y:
			return false
	return true


## The most frames [method sit_on] waits for a hidden copy's measurement of its look before measuring itself (a copy
## freed mid-way never finishes): per seat height a measurement takes at most four rounds of forty frames (the grounded
## seat) and the recorded clips once (under 8 s, 480 frames at 60 per second); the depiction files hold two or three
## heights, and the sets' own measurements take a few frames more.
const PREMEASURE_WAIT_FRAMES := 2400


## This body's entry in [member _seat_cache], its measurement dictionaries bound to the shared ones.
func _bind_seat_cache() -> Dictionary:
	var key := "%s@%.4f" % [_look, scale.y]
	if not _seat_cache.has(key):
		_seat_cache[key] = {"over": {}, "hips": {}, "reach": {}, "grounded": {}, "flex": {}, "busy": 0}
	var e: Dictionary = _seat_cache[key]
	_seat_over = e["over"]
	_seat_reach = e["reach"]
	_seat_hips = e["hips"]
	_seat_grounded = e["grounded"]
	return e


## The key of one seat's measurements in the look's cache: the set the seat takes and its surface height (mm).
func _seat_key(surface_y: float) -> String:
	return "%s@%d" % [_set_for_surface(surface_y), roundi(surface_y * 1000.0)]


## Whether every seat height of `heights` is already measured for this look (so no copy is needed).
func seats_measured(heights: Array) -> bool:
	var e := _bind_seat_cache()
	if (e["over"] as Dictionary).size() < SIT_SETS.size():
		return false
	for h: float in heights:
		var key := _seat_key(h)
		if seat_unreached(h):
			continue
		if not (e["grounded"] as Dictionary).has(key) or not (e["flex"] as Dictionary).has(key):
			return false
	return true


## Measure, on this body, every seat set and every seat height of `heights` (metres) as [method sit_on] would, into
## the look's shared cache: the sets' seated loops, the grounded hips-over-seat and the hip flexion over the played
## clips ([method seat_cut]). Meant for a hidden copy of a body (S34-f C4: never shown, freed afterwards), so the shown
## bodies of the look sit without hiding to measure; awaitable. The gate (`tools/sit_gates.gd`) measures its bodies
## the same way before it plays a seat.
func premeasure(heights: Array) -> void:
	if not is_inside_tree() or _tree == null:
		return
	var e := _bind_seat_cache()
	e["busy"] = int(e["busy"]) + 1
	var shown := _inst.visible
	_inst.visible = false
	_enter_seat()
	for kind: String in SIT_SETS:
		await _measure_seat(kind)
	for h: float in heights:
		_seat_set = _set_for_surface(h)
		var over: float = _seat_over.get(_seat_set, -1.0)
		_seat_surface = h
		_seat_over_take = over
		if seat_unreached(h):
			continue
		if over > 0.0 and _feet != null:
			over = await _measure_seat_grounded(h, over)
		_seat_over_ik = over
		_seat_ik_on = true
		if over > 0.0:
			await _measure_seat_flexion(h, over)
	_leave_seat()
	_play("move", true)
	_inst.visible = shown
	e["busy"] = int(e["busy"]) - 1


## Whether a hidden measurement plays the clips ([method _measure_seat_flexion]): the clips' ends are then not
## reported ([signal seat_settled]).
var _quiet := false


## The most hip flexion (degrees, the higher side) over the recorded clips of the seat's set -- `SitDown`, the seated
## loop once, `StandUp` -- played hidden onto a surface `surface_y` high with the fit applied (I-34f-7: pelvis height
## `over` above the surface, the planted feet grounded and stepped forward by `FootGrounding`), each frame read after
## every modifier, by `JointAngles.hip_flexion` (the gate's own reading). The frames of `SitDown` drawn while the
## cross-fade out of the standing loop runs are left out, as the gate judges them by the standing loop's rows
## (operator ruling 2026-11-29). With no slide (depth 0): the take's horizontal path moves the whole body and the
## floor, not a joint. Measured on the reference floor ([method _reference_floor]), so it is the seat gate's number
## wherever the body stands. Cached per look and seat ([method _seat_key]); awaitable.
func _measure_seat_flexion(surface_y: float, over: float) -> float:
	var flex: Dictionary = _bind_seat_cache()["flex"]
	var key := _seat_key(surface_y)
	if flex.has(key):
		return flex[key]
	var was := _seat_phase
	var shown := _inst.visible
	_inst.visible = false
	_reference_floor(true)
	_quiet = true
	_seat_y = surface_y + over
	_seat_depth = 0.0
	var ax := JointAngles.axes(skeleton)
	var playback := _tree.get("parameters/playback") as AnimationNodeStateMachinePlayback
	var worst := -INF
	_seat_phase = "down"
	_seat_left_move = false
	_play("%s_down" % _seat_set, false)
	var idle_s := (_sit_clips(_seat_set)["SitIdle"] as Animation).length
	var idle_t := 0.0
	# the clips end by themselves (`down` -> `idle` at the clip's end, `up` -> standing), each well under the cap
	for k in 4000:
		await skeleton.skeleton_updated
		var state := String(playback.get_current_node())
		var fading := state != "%s_down" % _seat_set or playback.get_current_play_position() < SEAT_XFADE_S
		if not (_seat_phase == "down" and fading):
			for side: String in ["Left", "Right"]:
				worst = maxf(worst, JointAngles.hip_flexion(skeleton, side, ax))
		if _seat_phase == "idle":
			idle_t += get_process_delta_time()
			if idle_t >= idle_s:
				_seat_phase = "up"
				_play("%s_up" % _seat_set, false)
		elif _seat_phase == "" or not _sitting:
			break
	flex[key] = worst
	# standing again, as after [method _measure_seat_grounded]: the IK's carried residual cleared, the body back on its
	# standing offset, then seated again for the caller
	_quiet = false
	_seat_phase = "measure"
	_inst.position = Vector3(0.0, -_ground.sole_y if _ground else 0.0, 0.0)
	if _feet:
		_feet.set_enabled(false)
	_play("move", true)
	await get_tree().process_frame
	await get_tree().process_frame
	_reference_floor(false)
	_enter_seat()
	_inst.visible = shown
	_seat_phase = was
	return worst


## Whether the body is seated (or sitting down or getting up).
func is_sitting() -> bool:
	return _sitting


## Whether a transition is running (sitting down, getting up, or the first measurement of a set), so a caller does
## not start another.
func is_settling() -> bool:
	return _seat_phase in ["down", "up", "measure", "fit"]


## The seat set whose take sits nearest a hips height `hips_y` (world metres): each take's own seated hips height,
## scaled from its performer to this body by the two rest hips heights, the boundary their midpoint (SD-34f-2: no
## world or kind name decides it).
func _set_for_hips(hips_y: float) -> String:
	var body_h := _rest_hips_y() * scale.y
	var best := "chair"
	var gap := INF
	for kind: String in SIT_SETS:
		var d := sit_data(kind)
		if d.is_empty():
			continue
		var take_hips := float(d["seated_hips_height_m"]) / float(d["rest_hips_height_m"]) * body_h
		if absf(take_hips - hips_y) < gap:
			gap = absf(take_hips - hips_y)
			best = kind
	return best


## The set for a seat surface `surface_y` high, by this body's leg length against the seat (coordinator decision
## D-s4-1, 2026-11-30): the set whose take sits nearest this body's hips height on this seat ([method _set_for_hips],
## the take's seated hips height scaled by this body's own, with the chair loop's hips-over-seat), where this body's
## reach on it ([method seat_reach]) is at least the seat -- the legs stand the feet on the floor, the foot grounding
## raising them by the difference. Where it is not, of the other sets that reach, the one with the least to raise;
## where none reaches, the one with the most reach (the seat is then `cut`, [method seat_unreached]). Before the sets
## are measured on this body: by hips height alone. No world, kind or body name decides it.
func _set_for_surface(surface_y: float) -> String:
	var near := _set_for_hips(surface_y + float(_seat_over.get("chair", 0.0)))
	if _seat_reach.size() < SIT_SETS.size() or float(_seat_reach[near]) >= surface_y:
		return near
	var best := ""
	var most := ""
	for kind: String in SIT_SETS:
		var r := float(_seat_reach[kind])
		if most == "" or r > float(_seat_reach[most]):
			most = kind
		if r >= surface_y and (best == "" or r < float(_seat_reach[best])):
			best = kind
	return best if best != "" else most


## Measure, once per set on this body, the seated loop's hips height and hips-over-seat: the loop is started hidden
## for the two frames the tree needs to write the pose. Selects the set. Returns the hips-over-seat (world metres),
## or -1.
func _measure_seat(kind: String) -> float:
	_seat_set = kind
	if not _seat_over.has(kind):
		var was := _seat_phase
		_seat_phase = "measure"
		var shown := _inst.visible
		_inst.visible = false
		# the take's own seated pose is measured, before any fit: no foot IK on it
		if _feet:
			_feet.set_enabled(false)
		_play("%s_idle" % kind, true)
		await get_tree().process_frame
		await get_tree().process_frame
		_seat_hips[kind] = skeleton.get_bone_global_pose(skeleton.find_bone("Hips")).origin.y
		_seat_over[kind] = SeatContact.hips_over_seat(self)
		_seat_reach[kind] = _reach_now()
		# back to standing, so a transition starts from the standing state the body was drawn in: still hidden, and
		# with the IK still off, until the tree has written the standing pose again (two frames, as above), so
		# neither the drawing nor the IK's carried residual keeps anything of the measured seated pose
		_play("move", true)
		await get_tree().process_frame
		await get_tree().process_frame
		if _feet:
			_feet.set_enabled(true)
		_inst.visible = shown
		_seat_phase = was
	return _seat_over[kind]


## The body's reach in its current (seated, unfitted) pose ([method seat_reach]): its lowest seat vertex over its
## lowest sole, world metres; -1 where either cannot be measured.
func _reach_now() -> float:
	var seat := SeatContact.lowest(self)
	if _ground == null or seat == INF:
		return -1.0
	var sole := _ground.lowest()
	if sole == INF:
		return -1.0
	# the support points are in the floor node's frame (this node: upright, turned about the vertical only)
	return seat - (global_transform * Vector3(0.0, sole, 0.0)).y


## The standing corrections stood down: seated, the contact is the seat, not the floor, and the standing posture
## tucks arms and thighs in against the clip. The fit's third part (I-34f-7 (c)): with foot grounding on, the hips
## are no longer lifted to the floor, but `FootGrounding`'s IK (`DEP-144`) keeps the recorded planted feet on it
## after the pelvis has been moved to the seat; a body sitting is still, so both feet count as planted.
func _enter_seat() -> void:
	_sitting = true
	if _posture:
		_posture.active = false
	_ground_feet(true)


## The seat fit's feet: `seated` stops the hips lift and keeps the IK on the planted feet; without foot grounding
## the floor contact simply stands down, as before S34-f.
func _ground_feet(seated: bool) -> void:
	if _ground == null:
		return
	if _feet == null:
		_ground.active = not seated
		_ground.lift_hips = true
		return
	_ground.active = true
	_ground.lift_hips = not seated
	if seated:
		_feet.body_speed = 0.0
	_feet.set_enabled(true)


## Standing again: the corrections back on, the soles on the floor, the body back on its node.
func _leave_seat() -> void:
	_sitting = false
	_seat_phase = ""
	_seat_depth = 0.0
	if _feet:
		_feet.seat_share = 0.0
		_feet.seat_advance_weight = 0.0
	if _posture:
		_posture.active = true
	_ground_feet(false)
	if _ground:
		_ground.active = true
	if _inst != null:
		_inst.position = Vector3(0.0, -_ground.sole_y if _ground else 0.0, 0.0)


func _play(state: String, at_once: bool) -> void:
	if _tree == null:
		return
	var playback := _tree.get("parameters/playback") as AnimationNodeStateMachinePlayback
	if playback == null:
		return
	if at_once:
		playback.start(state)
	else:
		playback.travel(state)


## The hips-over-seat as drawn on a surface `surface_y` high, with the feet grounded (fit (a) measured with fit (c)
## applied; S34-f §15, 2026-11-30). The take's own measurement (`over`, IK off) holds where the recorded feet reach
## the floor; where the seat is lower than the recorded shins (a long-legged body on a 0.45 m chair), `DEP-144`'s IK
## lifts the feet and the thighs with them, and the seat vertex rises off the seat (G-13 measured +22..+33 mm). So
## the seated loop is drawn hidden on this surface with the IK on, and the pelvis is lowered until the drawn seat
## vertex is on the surface (at most four rounds, until a round moves it less than 2 mm, a tenth of G-13's bound).
## Cached per set and surface height (mm) on the body: the first sit on a new height hides the body for up to about a
## second while it is measured (as the set's own measurement already hides it for a few frames). Measured on the
## reference floor ([method _reference_floor]): the seat gate's number wherever the body stands.
func _measure_seat_grounded(surface_y: float, over: float) -> float:
	var key := _seat_key(surface_y)
	if _seat_grounded.has(key):
		return _seat_grounded[key]
	var was := _seat_phase
	var shown := _inst.visible
	_inst.visible = false
	_reference_floor(true)
	_seat_phase = "fit"
	_seat_depth = 0.0
	_play("%s_idle" % _seat_set, true)
	var hi := skeleton.find_bone("Hips")
	for i in 4:
		_seat_y = surface_y + over
		_fit_seat()
		# the drawn hips-over-seat once the tree, the pelvis offset and the IK have settled: unchanged (0.5 mm) over
		# two frames running, after at least ten frames (the tree's two, the IK's ramp) and at most forty
		var drawn := INF
		var calm := 0
		for k in 40:
			# read inside the skeleton's update: outside it the poses are the animation's, before the modifiers
			await skeleton.skeleton_updated
			var hips := (skeleton.global_transform * skeleton.get_bone_global_pose(hi)).origin.y
			var now := hips - SeatContact.lowest(self)
			calm = calm + 1 if absf(now - drawn) < 0.0005 else 0
			drawn = now
			if k >= 9 and calm >= 2:
				break
		if not is_finite(drawn) or drawn <= 0.0:
			break
		# both world metres, as `over` is (`SeatContact.hips_over_seat`)
		var step := drawn - over
		over = drawn
		if absf(step) < 0.002:
			break
	_seat_grounded[key] = over
	# back to standing as in [method _measure_seat]: the IK off (its carried residual cleared) until the tree has
	# written the standing pose again, and the body back on its standing offset ("measure": the fit stays out, so the
	# first frame of the transition does not start from the seated offset)
	_seat_phase = "measure"
	_inst.position = Vector3(0.0, -_ground.sole_y if _ground else 0.0, 0.0)
	_feet.set_enabled(false)
	_play("move", true)
	await get_tree().process_frame
	await get_tree().process_frame
	_reference_floor(false)
	_feet.set_enabled(true)
	_inst.visible = shown
	_seat_phase = was
	return over


## The fit of the playing seat clip, every frame (I-34f-7): (1) height: the pelvis offset blends from the standing
## offset (soles on the floor) to the seated one (the body's seat vertex on the surface) in step with the clip's own
## hips, between the rest hips height and the seated loop's; (2) depth: the take's own horizontal path (sidecar, in
## rest hips heights; the import normalised the hips the same way), its forward part scaled so the transition starts
## or ends `_seat_depth` in front of the node. And the phase advances when the state machine has left the clip.
func _fit_seat() -> void:
	if _inst == null or skeleton == null or _tree == null or _seat_phase in ["", "measure"]:
		if _feet:
			_feet.seat_share = 0.0
			_feet.seat_advance_weight = 0.0
		return
	var playback := _tree.get("parameters/playback") as AnimationNodeStateMachinePlayback
	var state := String(playback.get_current_node())
	if _seat_phase == "down" and state == "%s_idle" % _seat_set and _seat_left_move:
		_seat_phase = "idle"
		if not _quiet:
			seat_settled.emit("down", Vector3.ZERO)
	elif _seat_phase == "up" and state == "move":
		var offset := global_transform.basis * Vector3(_inst.position.x, 0.0, _inst.position.z)
		_leave_seat()
		if not _quiet:
			seat_settled.emit("up", offset)
		return
	if state == "%s_down" % _seat_set:
		_seat_left_move = true
	var hi := skeleton.find_bone("Hips")
	var h_rest := _rest_hips_y()
	var h_seat: float = _seat_hips.get(_seat_set, h_rest)
	var h_now := skeleton.get_bone_global_pose(hi).origin.y
	var blend := 1.0
	if _seat_phase in ["down", "up"] and h_rest - h_seat > 1e-4:
		blend = clampf((h_rest - h_now) / (h_rest - h_seat), 0.0, 1.0)
	var y_stand := -_ground.sole_y if _ground else 0.0
	# the grounded hips-over-seat holds only while the IK stands the feet on a drawn floor; else the take's own
	if _seat_phase in ["down", "idle", "up"] and _seat_over_take > 0.0 and _seat_over_ik > 0.0:
		var on := feet_on_floor()
		if on != _seat_ik_on:
			_seat_ik_on = on
			_seat_y = _seat_surface + (_seat_over_ik if on else _seat_over_take)
	var y_seat := _seat_y / maxf(scale.y, 0.01) - h_seat
	var pos := Vector3(0.0, lerpf(y_stand, y_seat, blend), 0.0)
	# fit 4 (I-34f-7 (d)): while a seat clip plays the foot grounding steps a raised planted foot forward along the floor
	# (`FootGrounding.seat_advance`), entering over the engine's own cross-fade into `SitDown` and leaving over the
	# same time at the end of `StandUp` (`SEAT_XFADE_S`), so the step is never taken in one frame (D-s6 fix (3))
	if _feet:
		_feet.seat_share = blend
		var w := 1.0
		if _seat_phase == "down":
			w = clampf(playback.get_current_play_position() / SEAT_XFADE_S, 0.0, 1.0) \
				if state == "%s_down" % _seat_set else 0.0
		elif _seat_phase == "up" and state == "%s_up" % _seat_set:
			var left := playback.get_current_length() - playback.get_current_play_position()
			w = clampf(left / SEAT_XFADE_S, 0.0, 1.0)
		_feet.seat_advance_weight = w
		# not where the legs reach the floor from neither set (D-s4-1, a `cut`): lowering the feet onto it there would
		# pull the legs, and the pelvis with them, into the seat
		_feet.seat_feet_on_floor = bool(SIT_FEET_ON_FLOOR.get(_seat_set, false)) and not seat_unreached(_seat_surface)
	if _seat_phase in ["down", "up"] and _seat_depth > 0.0:
		var clip := "SitDown" if _seat_phase == "down" else "StandUp"
		var path: Array = sit_data(_seat_set).get("actions", {}).get(clip, {}).get("hips_path", [])
		if path.size() >= 2:
			var here := _path_at(path, playback.get_current_play_position())
			var end: Array = path[0] if _seat_phase == "down" else path[path.size() - 1]
			var far := -float(end[2]) * h_rest   # the take's own forward distance at the far end, skeleton units
			var k := _seat_depth / far if far > 1e-3 else 0.0
			pos.x = here.x * h_rest
			pos.z = -here.y * h_rest * k
	_inst.position = pos


## The sidecar path at `t` seconds, linearly between its samples: (lateral, Blender-forward) in rest hips heights.
static func _path_at(path: Array, t: float) -> Vector2:
	var i := 0
	while i < path.size() - 2 and float(path[i + 1][0]) < t:
		i += 1
	var a: Array = path[i]
	var b: Array = path[i + 1]
	var span := maxf(float(b[0]) - float(a[0]), 1e-6)
	var w := clampf((t - float(a[0])) / span, 0.0, 1.0)
	return Vector2(lerpf(a[1], b[1], w), lerpf(a[2], b[2], w))


## The skeleton's rest hips height (skeleton space).
func _rest_hips_y() -> float:
	var hi := skeleton.find_bone("Hips") if skeleton else -1
	return skeleton.get_bone_global_rest(hi).origin.y if hi >= 0 else 1.0



func _ready() -> void:
	if _sitting:
		_settle_seat()
	_blink_rng.seed = get_instance_id()
	_blink_next = _blink_rng.randf_range(0.5, 4.0)


## One blink: 70 ms closing, 30 ms shut, 120 ms opening -- the lid comes down
## faster than it goes up. Every 2.4-5.5 s, and one time in six a double.
func _process(delta: float) -> void:
	if _sitting:
		_fit_seat()
	if _feet:
		# a seat clip moves the legs while the body stays put: no residual of the last frame is carried
		_feet.pose_still = _seat_phase not in ["down", "up", "measure"]
	if _blink_idx < 0:
		return
	if blink_hold >= 0.0:
		_face.set_blend_shape_value(_blink_idx, blink_hold)
		return
	_blink_t += delta
	var w := 0.0
	var t := _blink_t - _blink_next
	if t >= 0.0:
		if t < 0.07:
			w = t / 0.07
		elif t < 0.10:
			w = 1.0
		elif t < 0.22:
			w = 1.0 - (t - 0.10) / 0.12
		else:
			_blink_t = 0.0
			if _blink_double:
				_blink_double = false
				_blink_next = 0.12
			else:
				_blink_double = _blink_rng.randf() < 0.16
				_blink_next = _blink_rng.randf_range(2.4, 5.5)
	_face.set_blend_shape_value(_blink_idx, w * BLINK_PEAK)


## The hips can only be measured once the tree has actually written the seated
## pose. A single deferred call is too early -- it measures the standing pose
## and places the body half a metre out, which is what the first version did.
func _settle_seat() -> void:
	await get_tree().process_frame
	await get_tree().process_frame
	_seat_hips[_seat_set] = skeleton.get_bone_global_pose(skeleton.find_bone("Hips")).origin.y
	_place_on_seat()


## Put the hips on the seat the caller says the person is sitting on.
##
## The first version solved for the feet instead -- drop the body until they
## reach y = 0 -- and let the hips land wherever the pose put them, about
## 0.39 m, which is below every chair in the scene. A seated person's contact
## with the world is the seat, not the floor.
func _place_on_seat() -> void:
	var hi := skeleton.find_bone("Hips")
	if hi < 0 or _inst == null:
		return
	var hips_y := skeleton.get_bone_global_pose(hi).origin.y * scale.y
	_inst.position.y = (_seat_y - hips_y) / maxf(scale.y, 0.01)
	# Report the foot clearance, so a seat height that does not suit the pose
	# shows up in the log rather than only in a screenshot from one angle.
	var lowest := INF
	for bone in ["LeftFoot", "RightFoot"]:
		var i := skeleton.find_bone(bone)
		if i >= 0:
			lowest = minf(lowest, skeleton.get_bone_global_pose(i).origin.y)
	if lowest < INF:
		var foot: float = (lowest + _inst.position.y) * scale.y
		if absf(foot) > 0.10:
			push_warning("human.gd: seated on a %.2f m seat leaves the feet %+.2f m off the floor"
				% [_seat_y, foot])
