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
## The animation state machine's locomotion state (Stand, Walk and Jog blended by speed), named once: every script
## that plays or reads it uses this name. It shares its spelling with an action type and builds no request (the
## client-rules scan admits it here, `tests/acceptance/tests/client_rules.rs`).
const MOVE_STATE := "move"
## Sitting down, sitting and getting up: recorded CMU motion capture takes, one per seat kind (`DEP-166`,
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
## The body goes where its back is. Set before [method set_gait] by who moves it.
var backward := false
## The standing arms clear the body (`arm_clearance.gd`, PR S26-ac): null for a body with no baked table (the town
## figure), when [member ArmClearance.enabled] is off, or when its table was refused.
var _arms: ArmClearance
## The arms beside a taken seat (`seated_arms.gd`): null for a body with no table (the town figure).
var seated_arms: SeatedArms
var _speed := 0.0
## Where the locomotion blend stands now, between the clips' speeds ([method set_gait]).
var _blend := 0.0
## The seat logic ([HumanSeat]), made with the body.
var seat := HumanSeat.new(self)
## What decides this body's geometry: the scene and, for the stock bodies, the slot and the optional garments
## (colours do not change a vertex). Set by [method build] / [method build_character].
var _look := ""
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

## How long a hand takes to a place it holds on to, or back, seconds. Healthy adults reach for a glass, at a speed of their
## own choosing, in 1.01 s (SD 0.22; the 16 younger ones; PeerJ, 2023, table 2, https://pmc.ncbi.nlm.nih.gov/articles/PMC10740664/).
@export var hand_raise_s := 1.0
## Where the reference body's hand is going, 1 at the strap and 0 off it. It takes [member hand_raise_s] for the whole way, whatever the
## speed does meanwhile: with the speed's own share it was back at the strap within three frames of a stop (#1020).
var _grip_goal := 1.0
## How many times faster than a real walk the body is played: the hand is too.
var _grip_lapse := 1.0
## How far along its way the hand is; `Posture.grip_weight` starts and ends it gently.
var _gripped := 1.0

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
	if body == Body.REFERENCE:
		h._clear_arms(ArmClearance.reference_id())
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
	h._clear_arms(String(m.get("id", "")))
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
	return seat._seat_set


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
## The arms' clearance standing, walking and jogging (`arm_clearance.gd`), from the body's baked table (one block per
## locomotion clip, each checked against the playing clip), after the tree is built and after `GroundContact` and
## `FootGrounding` in the skeleton's modifier order. Nothing here is per person.
func _clear_arms(id: String) -> void:
	var ap := _player()
	var anims := {"Stand": _stand_clip(), "Walk": ap.get_animation("Walk") if ap else null,
		"Jog_Fwd": ap.get_animation("Jog_Fwd") if ap else null}
	_arms = ArmClearance.for_body(self, skeleton, id, anims)
	seated_arms = SeatedArms.for_body(self, skeleton, id)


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
	# a transition (a person first seen seated, the probes, a cut seat), by the same cross-fade as the others
	# (`SEAT_XFADE_S`; the hidden measurements start their states at once, `_play(..., true)`).
	var machine := AnimationNodeStateMachine.new()
	machine.add_node(MOVE_STATE, move, Vector2(0, 0))
	var row := 1
	for kind: String in SIT_SETS:
		for pair in [["down", "SitDown"], ["idle", "SitIdle"], ["up", "StandUp"]]:
			var n := AnimationNodeAnimation.new()
			n.animation = "%s_%s" % [kind, pair[1]]
			machine.add_node("%s_%s" % [kind, pair[0]], n, Vector2(300 * row, 200 * (["down", "idle", "up"].find(pair[0]))))
		_seat_transition(machine, MOVE_STATE, kind + "_down", false)
		_seat_transition(machine, kind + "_down", kind + "_idle", true)
		_seat_transition(machine, kind + "_idle", kind + "_up", false)
		_seat_transition(machine, kind + "_up", MOVE_STATE, true)
		_seat_transition(machine, MOVE_STATE, kind + "_idle", false)
		_seat_transition(machine, kind + "_idle", MOVE_STATE, false)
		row += 1
	# a body plays its locomotion from its first frame, as before the seat states: the machine advances from Start to
	# `move` by itself (an ENABLED transition waits for a travel, and a body nobody sat or stood again stayed in its
	# rest pose: `cast.py ground` measured static bodies, #704)
	var start := AnimationNodeStateMachineTransition.new()
	start.xfade_time = 0.0
	start.advance_mode = AnimationNodeStateMachineTransition.ADVANCE_MODE_AUTO
	machine.add_transition("Start", MOVE_STATE, start)

	_tree = AnimationTree.new()
	_tree.name = "AnimationTree"
	_tree.tree_root = machine
	# The node has to be in the tree before either path can be resolved.
	inst.add_child(_tree)
	_tree.anim_player = _tree.get_path_to(player)
	_tree.active = true
	_tree.mixer_applied.connect(_on_animated)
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


## The locomotion clips of the blend space, in the order of their points (`_build_tree`).
const LOCOMOTION := ["Stand", "Walk", "Jog_Fwd"]


## A locomotion clip's playback position, seconds, or null when the tree has no such point: the blend point's own
## `current_position`. Under `sync = true` a point whose weight is 0 keeps advancing at the tree's rate, wrapped at
## its own clip's length (verified on Godot 4.7.2, PR S26-ad AC-12), so a clip that takes over is read where it has
## got to, never from 0. `ArmClearance` indexes each clip's baked rows by it, and the pipeline's ground probe reads it
## to tell a played Stand loop from a frozen one and to index its dumps (`tools/character_pipeline/godot/pose_sheet.gd`,
## `probe_gait.gd`). The path is this file's tree layout, kept here beside the tree it names.
func clip_position(clip: String) -> Variant:
	if _tree == null or clip not in LOCOMOTION:
		return null
	var at: Variant = _tree.get("parameters/move/Locomotion/%s/current_position" % clip)
	return at if typeof(at) in [TYPE_FLOAT, TYPE_INT] else null


## Each locomotion clip's weight in what the body draws, {clip: 0..1}: the 1D blend space's own, linear between
## neighbouring points (below walking pace Stand 1 - b / walk and Walk b / walk; above it `set_gait` pins the blend
## to the walk or the jog point, so one of them is 1), times how much of the pose is locomotion ([method _move_share]).
## `ArmClearance` sums its per-clip corrections by them.
func clip_weights() -> Dictionary:
	var out := {"Stand": 0.0, "Walk": 0.0, "Jog_Fwd": 0.0}
	var share := _move_share()
	if share <= 0.0:
		return out
	var blend: Variant = _tree.get("parameters/move/Locomotion/blend_position")
	if typeof(blend) not in [TYPE_FLOAT, TYPE_INT]:
		return out
	var b := clampf(float(blend), 0.0, _jog_mps)
	if b <= _walk_mps:
		var u := b / maxf(_walk_mps, 1e-3)
		out["Stand"] = 1.0 - u
		out["Walk"] = u
	else:
		var v := (b - _walk_mps) / maxf(_jog_mps - _walk_mps, 1e-3)
		out["Walk"] = 1.0 - v
		out["Jog_Fwd"] = v
	for clip: String in out:
		out[clip] *= share
	return out


## How much of the drawn pose is locomotion, 0..1: 1 standing or walking, 0 in a seat's clips, and between them the
## engine's own cross-fade ([constant SEAT_XFADE_S]). Cut off at the fade's start instead, the arms' correction, some
## 20 degrees, went in one frame, and the hand with it by up to 13 cm (#1121).
func _move_share() -> float:
	if _tree == null:
		return 0.0
	var playback := _tree.get("parameters/playback") as AnimationNodeStateMachinePlayback
	if playback == null:
		return 1.0
	var from := String(playback.get_fading_from_node())
	var length := playback.get_fading_length()
	var arrived := clampf(playback.get_fading_position() / length, 0.0, 1.0) if from != "" and length > 0.0 else 1.0
	if String(playback.get_current_node()) == MOVE_STATE:
		return arrived
	return 1.0 - arrived if from == MOVE_STATE else 0.0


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
##
## `time_scale` is how many world seconds pass in a wall second. Which gait it is, a walk or a jog, is the
## world's pace (`speed_mps / time_scale`): at 12x a person walking 1.34 m a world second is a time-lapse of a
## walk, the walk clip played faster, never a jog (operator, 2026-12-22; `ARC-391`).
##
## `follow` is the share of the way from the walk clip to the jog clip, or back, that is taken now: a caller that steps
## the body every frame passes less than 1, so the one blends into the other and never switches in one frame (#1016).
##
## `ground_mps` is the body's own speed over the ground, where the legs' `speed_mps` only follows it; below 0 they are one.
##
## Going [member backward], the clips play backward: played forward, the foot that stands would slide at twice the speed.
func set_gait(speed_mps: float, time_scale := 1.0, follow := 1.0, ground_mps := -1.0) -> void:
	if _tree == null:
		return
	var s := maxf(scale.y, 0.01)
	var want := maxf(speed_mps, 0.0) / s
	if _arms != null and absf(speed_mps - _speed) > 1e-4:
		_arms.reset_limit()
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
		var jog := want / maxf(time_scale, 1.0) >= (_walk_mps + _jog_mps) * 0.5
		blend = _jog_mps if jog else _walk_mps
	if follow < 1.0 and maxf(_blend, blend) > _walk_mps:
		blend = lerpf(maxf(_blend, _walk_mps), blend, follow)
	# out of a jog the blend is behind the speed: below the walk it goes on down by that share of the walk a frame
	if follow < 1.0:
		blend = maxf(blend, minf(_blend, _walk_mps) - follow * _walk_mps)
	_blend = blend
	if want > _walk_mps or blend > want:
		rate = want / blend
	_tree.set("parameters/move/Locomotion/blend_position", blend)
	_tree.set("parameters/move/Rate/scale", -rate if backward else rate)
	# the joints of a time-lapse turn as many times faster as it is played: so do the limits that only stop pops
	var lapse := clampf(rate, 1.0, maxf(time_scale, 1.0))
	if _arms:
		_arms.time_lapse = lapse
	if _ground:
		# standing and walking, a foot is always on the floor: hold it there; a jog leaves the floor on purpose
		_ground.pin = 1.0 - smoothstep(_walk_mps, _jog_mps, blend)
	if _feet:
		_feet.gait_speed = maxf(speed_mps, 0.0)
		_feet.body_speed = maxf(speed_mps, 0.0) if ground_mps < 0.0 else ground_mps
		_feet.time_lapse = lapse
	if _posture:
		_posture.tweak_weight = clampf(blend / _walk_mps, 0.0, 1.0)
		if _body == Body.REFERENCE:
			# lets go of the strap as she sets off; see [member _grip_goal]
			_grip_goal = 1.0 - smoothstep(0.0, 0.5 * _walk_mps, blend)
			_grip_lapse = lapse


## The animation has written this frame's pose: an arm limit waiting for a new gait's first pose starts from it.
func _on_animated() -> void:
	if _arms:
		_arms.animated()
	if _posture and _body == Body.REFERENCE:
		_gripped = move_toward(_gripped, _grip_goal, get_process_delta_time() * _grip_lapse / hand_raise_s)
		_posture.grip_weight = smoothstep(0.0, 1.0, _gripped)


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


## The seat logic ([HumanSeat], `human_seat.gd`): sitting, standing, the seat measurements and the `cut` rule.
## The calls below delegate to it.
func sit(seat_y := 0.45) -> void:
	seat.sit(seat_y)


## [method HumanSeat.sit_on]. Awaitable.
func sit_on(surface_y: float, animate := false, depth_m := 0.0) -> float:
	return await seat.sit_on(surface_y, animate, depth_m)


## [method HumanSeat.seat_settled_pose]. Awaitable.
func seat_settled_pose() -> void:
	await seat.seat_settled_pose()


## [method HumanSeat.seat_loop_start]. Awaitable.
func seat_loop_start() -> bool:
	return await seat.seat_loop_start()


## [method HumanSeat.stand].
func stand(animate := false, depth_m := 0.0) -> void:
	seat.stand(animate, depth_m)


## [method HumanSeat.seat_flexion].
func seat_flexion(surface_y: float) -> float:
	return seat.seat_flexion(surface_y)


## [method HumanSeat.seat_cut].
func seat_cut(surface_y: float) -> bool:
	return seat.seat_cut(surface_y)


## [method HumanSeat.seat_reach].
func seat_reach(kind: String) -> float:
	return seat.seat_reach(kind)


## [method HumanSeat.seat_unreached].
func seat_unreached(surface_y: float) -> bool:
	return seat.seat_unreached(surface_y)


## [method HumanSeat.seats_measured].
func seats_measured(heights: Array) -> bool:
	return seat.seats_measured(heights)


## [method HumanSeat.premeasure]. Awaitable.
func premeasure(heights: Array) -> void:
	await seat.premeasure(heights)


## Whether the body is seated (or sitting down or getting up).
func is_sitting() -> bool:
	return seat.is_sitting()


## [method HumanSeat.is_settling].
func is_settling() -> bool:
	return seat.is_settling()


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


## The skeleton's rest hips height (skeleton space).
func _rest_hips_y() -> float:
	var hi := skeleton.find_bone("Hips") if skeleton else -1
	return skeleton.get_bone_global_rest(hi).origin.y if hi >= 0 else 1.0


func _ready() -> void:
	if seat._sitting:
		seat._settle_seat()
	_blink_rng.seed = get_instance_id()
	_blink_next = _blink_rng.randf_range(0.5, 4.0)


## The seat's part of a drawn frame, before the animation advances; a measurement calls it for each of its steps
## ([method HumanSeat._each_step]).
func _seat_frame() -> void:
	if seat._sitting:
		seat._fit_seat()
	if _feet:
		# a seat clip moves the legs while the body stays put: no residual of the last frame is carried
		_feet.pose_still = seat._seat_phase not in ["down", "up", "off", "measure"]


## One blink: 70 ms closing, 30 ms shut, 120 ms opening -- the lid comes down
## faster than it goes up. Every 2.4-5.5 s, and one time in six a double.
func _process(delta: float) -> void:
	_seat_frame()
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

