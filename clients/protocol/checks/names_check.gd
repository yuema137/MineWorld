extends SceneTree

# The reader check for place names (`ARC-363`, pr-pdn C2): `shown_name`, `door_names` and `form_for` of
# `clients/protocol/mineworld/observation.gd`, over synthetic frames in the shapes `naming` discloses
# (`systems/naming/tests/places.rs` pins the writer's side).
#
#   godot --headless --path clients/protocol --script res://checks/names_check.gd
#
# Every expected value is written by hand from the frame, never computed by the code under test. Prints
# one `[names] PASS|FAIL <claim>: <observed>` line per claim and exits 1 if any fails.

const Observation := preload("res://mineworld/observation.gd")
const LocaleRule := preload("res://mineworld/locale.gd")

## The shared golden the Rust and Python selectors also read (`ARC-129`, `ARC-363`).
const GOLDEN := "../../authoring/tests/fixtures/locale-selection.json"

const ME := "17"
const HERE := "7001"
const YARD := "7002"
const ATTIC := "7003"

var _failures := 0


func _init() -> void:
	_shown_names()
	_door_names()
	_nothing_named()
	_golden()
	print("[names] %s — %d failure(s)" % ["PASS" if _failures == 0 else "FAIL", _failures])
	quit(0 if _failures == 0 else 1)


func _claim(claim: String, observed: Variant, expected: Variant) -> void:
	var same := JSON.stringify(observed) == JSON.stringify(expected)
	if not same:
		_failures += 1
	print("[names] %s %s: %s%s" % ["PASS" if same else "FAIL", claim, JSON.stringify(observed),
		"" if same else "  (expected %s)" % JSON.stringify(expected)])


func _observation(place_components: Array) -> Observation:
	return Observation.new({"observer": ME, "at": 0,
		"self_location": {"place": {"entity": HERE, "entity_type": "place"}, "local": null, "facing": null},
		"entities": [
			{"id": HERE, "entity_type": "place", "tags": ["hall"], "components": place_components},
			{"id": ME, "entity_type": "person", "components": []},
		]})


func _named(payload: Dictionary) -> Dictionary:
	return {"entity": HERE, "component_type": "display-name", "schema_version": 1, "payload": payload}


func _shown_names() -> void:
	var obs := _observation([_named({"name": "Test Hall",
		"forms": {"zh_Hans": "测试大厅", "pt_BR": "Salão", "pt_PT": "Sala"}})])
	_claim("the locale's own form", obs.shown_name(HERE, "zh_Hans"), "测试大厅")
	_claim("the only form of the language part", obs.shown_name(HERE, "zh"), "测试大厅")
	_claim("two forms of the language part: the default", obs.shown_name(HERE, "pt"), "Test Hall")
	_claim("no form for the locale: the default", obs.shown_name(HERE, "fr"), "Test Hall")
	_claim("no locale: the default", obs.shown_name(HERE, ""), "Test Hall")
	_claim("display_name keeps the default", obs.display_name(HERE), "Test Hall")
	var plain := _observation([_named({"name": "Test Hall"})])
	_claim("a payload without forms: the default", plain.shown_name(HERE, "zh_Hans"), "Test Hall")


func _door_names() -> void:
	var obs := _observation([{"entity": HERE, "component_type": "door-names", "schema_version": 1,
		"payload": {"leads_to": [
			{"to": {"entity": YARD, "entity_type": "place"}, "name": "Test Yard", "forms": {"zh_Hans": "测试院子"}},
			{"to": {"entity": ATTIC, "entity_type": "place"}, "name": ""},
			"not an entry",
		]}}])
	var doors := obs.door_names()
	_claim("a named doorway is read; an empty name and a malformed entry are skipped", doors.keys(), [YARD])
	_claim("its form in zh_Hans", Observation.form_for(doors[YARD], "zh_Hans"), "测试院子")
	_claim("its default in en", Observation.form_for(doors[YARD], "en"), "Test Yard")


func _nothing_named() -> void:
	var obs := _observation([])
	_claim("no display-name: shown_name is empty", obs.shown_name(HERE, "zh_Hans"), "")
	_claim("no door-names: an empty map", obs.door_names(), {})


func _golden() -> void:
	var path := ProjectSettings.globalize_path("res://").path_join(GOLDEN)
	var golden: Variant = JSON.parse_string(FileAccess.get_file_as_string(path))
	if typeof(golden) != TYPE_DICTIONARY:
		_claim("the shared golden reads", path, "a JSON object")
		return
	for case in golden["matching"]:
		var matched: Variant = case["matched"]
		_claim("matching %s among %s" % [case["wanted"], case["offered"]],
			LocaleRule.matching(case["wanted"], case["offered"]), "" if matched == null else matched)
	for case in golden["names"]:
		_claim("%s in %s" % [case["default"], case["locale"]],
			Observation.form_for({"name": case["default"], "forms": case["forms"]}, case["locale"]), case["shown"])
