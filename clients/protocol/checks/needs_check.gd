extends SceneTree

# The reader check for `MineWorldNeeds` (`clients/protocol/mineworld/needs.gd`): the shapes the packs
# disclose, read through the module with no server. Synthetic frames only for this file; the recorded
# observations of tests/fixtures/observations/needs/ are checked by the claims added at C2.
#
#   godot --headless --path clients/protocol --script res://checks/needs_check.gd
#
# Every expected value is written by hand from the frame, never computed by the code under test
# (`step-15-demo-3d.md` §18.4 A-1). Prints one `[needs] PASS|FAIL <claim>: <observed>` line per claim
# and exits 1 if any fails.

const Observation := preload("res://mineworld/observation.gd")
const Needs := preload("res://mineworld/needs.gd")

const ME := "17"
const BOB := "18"
const EMPLOYER := "9001"
const WORKPLACE := "7001"

var _failures := 0


func _init() -> void:
	_own_needs()
	_asleep()
	_next_part()
	_lateness()
	_recorded()
	_food_energy()
	_nothing_disclosed()
	_felt()
	_felt_any_pack()
	print("[needs] %s — %d failure(s)" % ["PASS" if _failures == 0 else "FAIL", _failures])
	quit(0 if _failures == 0 else 1)


func _claim(claim: String, observed: Variant, expected: Variant) -> void:
	var same := JSON.stringify(observed) == JSON.stringify(expected)
	if not same:
		_failures += 1
	print("[needs] %s %s: %s%s" % ["PASS" if same else "FAIL", claim, JSON.stringify(observed),
		"" if same else "  (expected %s)" % JSON.stringify(expected)])


func _observation(components: Array, events: Array = []) -> Observation:
	return Observation.new({"observer": ME, "at": 0, "entities": [
		{"id": ME, "entity_type": "person", "components": components},
		{"id": BOB, "entity_type": "person", "components": []},
	], "events": events})


func _event(event_type: String, payload: Dictionary, id: String) -> Dictionary:
	return {"id": id, "at": 0, "event_type": event_type, "subjects": [], "participants": [],
		"payload": {"event_type": event_type, "schema_version": 1, "payload": payload}}


func _own_needs() -> void:
	var ana := _observation([{"component_type": "needs", "schema_version": 1, "payload": {"hunger": 640, "tiredness": 120,
		"words": {"hunger": "hungry", "tiredness": "ok"}, "asleep": false}}])
	_claim("own needs in the words map's order", Needs.own_needs(ana), [
		{"need": "hunger", "word": "hungry", "level": 640},
		{"need": "tiredness", "word": "ok", "level": 120}])
	var third := _observation([{"component_type": "needs", "schema_version": 1, "payload": {"hunger": "x", "tiredness": 300,
		"words": {"hunger": "peckish", "tiredness": "sleepy", "thirst": "peckish", "odd": 5}}}])
	_claim("a level that is not a number reads -1; a word that is not text is skipped; a third need reads",
		Needs.own_needs(third), [
		{"need": "hunger", "word": "peckish", "level": -1},
		{"need": "tiredness", "word": "sleepy", "level": 300},
		{"need": "thirst", "word": "peckish", "level": -1}])
	_claim("no needs record: none", Needs.own_needs(_observation([])), [])


func _asleep() -> void:
	var bob := Observation.new({"observer": ME, "at": 0, "entities": [
		{"id": BOB, "entity_type": "person", "components": [{"component_type": "asleep",
			"payload": {"asleep": true, "since": 82800}}]},
	], "events": []})
	_claim("another person's sleep, no alarm", Needs.asleep_of(bob, BOB), {"since": 82800, "alarm": null})
	var mine := _observation([{"component_type": "asleep", "payload": {"asleep": true, "since": 82800,
		"alarm": 108000}}])
	_claim("my own sleep with its alarm", Needs.asleep_of(mine, ME), {"since": 82800, "alarm": 108000})
	_claim("a sleep without since reads nothing", Needs.asleep_of(_observation([{"component_type": "asleep",
		"payload": {"asleep": true}}]), ME), {})
	_claim("awake, nothing disclosed", Needs.asleep_of(_observation([]), ME), {})


func _next_part() -> void:
	var punctual := _observation([{"component_type": "agenda", "payload": {"label": "work", "place": {
		"entity": WORKPLACE, "entity_type": "place"}, "since": 0, "until": 28800,
		"next": {"label": "work", "place": {"entity": WORKPLACE, "entity_type": "place"}, "from": 28800,
			"punctual": true}}}])
	_claim("the next part, punctual", Needs.next_part(punctual), {"label": "work", "place": WORKPLACE,
		"from": 28800, "punctual": true})
	var plain := _observation([{"component_type": "agenda", "payload": {"label": "rest", "place": {
		"entity": WORKPLACE, "entity_type": "place"}, "since": 0, "until": 3600}}])
	_claim("an agenda with no next part", Needs.next_part(plain), {})


func _lateness() -> void:
	var events := [
		_event("late-for-shift", {"employee": {"entity": ME, "entity_type": "person"},
			"employer": {"entity": EMPLOYER, "entity_type": "organization"}, "shift": 28800, "late_by": 900,
			"count": 1, "level": "notice", "absent": false}, "51"),
		_event("late-for-shift", {"employee": {"entity": BOB, "entity_type": "person"},
			"employer": {"entity": EMPLOYER, "entity_type": "organization"}, "shift": 28800, "late_by": 60,
			"count": 1, "level": "notice", "absent": false}, "52"),
		_event("late-for-shift", {"employee": {"entity": ME, "entity_type": "person"},
			"employer": {"entity": EMPLOYER, "entity_type": "organization"}, "shift": 115200,
			"late_by": 28800, "count": 2, "level": "warning", "absent": true}, "53"),
	]
	_claim("my lateness, oldest first, others' skipped", Needs.lateness(_observation([], events)), [
		{"id": "51", "employer": EMPLOYER, "late_by": 900, "count": 1, "level": "notice", "absent": false},
		{"id": "53", "employer": EMPLOYER, "late_by": 28800, "count": 2, "level": "warning", "absent": true}])
	_claim("no lateness fact: none", Needs.lateness(_observation([])), [])


## The recorded observations (tests/fixtures/observations/needs/, `SOURCE.md`): each expected value below
## was read from the file by hand, never from this reader.
func _recorded() -> void:
	var directory := ProjectSettings.globalize_path("res://").path_join("../../tests/fixtures/observations/needs")
	var night := _fixture(directory, "market-town-night")
	_claim("market town at night: my needs, in the pack's words", Needs.own_needs(night), [
		{"need": "hunger", "word": "peckish", "level": 593},
		{"need": "tiredness", "word": "tired", "level": 831}])
	_claim("market town at night: my sleep, with its alarm", Needs.asleep_of(night, "8"),
		{"since": 8700, "alarm": 33060})
	_claim("market town at night: my next part, not punctual", Needs.next_part(night),
		{"label": "coffee", "place": "2", "from": 25200, "punctual": false})
	_claim("market town at night: no lateness", Needs.lateness(night), [])
	var late := _fixture(directory, "commute-late")
	# Re-recorded with `felt` (PS-1, SOURCE.md): each row carries the server's words per locale.
	_claim("commute late: my needs, famished and exhausted", Needs.own_needs(late), [
		{"need": "hunger", "word": "famished", "level": 1000, "texts": {
			"en": {"state": "Hunger", "word": "famished"}, "zh_Hans": {"state": "饥饿", "word": "饿极了"}}},
		{"need": "tiredness", "word": "exhausted", "level": 1000, "texts": {
			"en": {"state": "Tiredness", "word": "exhausted"}, "zh_Hans": {"state": "疲倦", "word": "筋疲力尽"}}}])
	_claim("commute late: awake, no sleep", Needs.asleep_of(late, "8"), {})
	_claim("commute late: my next part is punctual", Needs.next_part(late),
		{"label": "work", "place": "1", "from": 113400, "punctual": true})
	_claim("commute late: the shift I never came to, told once", Needs.lateness(late), [
		{"id": "51", "employer": "12", "late_by": 16200, "count": 1, "level": "notice", "absent": true}])
	var sleeper := _fixture(directory, "commute-sleeper")
	_claim("commute sleeper: Ben's needs, fine and tired", Needs.own_needs(sleeper), [
		{"need": "hunger", "word": "ok", "level": 329},
		{"need": "tiredness", "word": "tired", "level": 714}])
	_claim("commute sleeper: Ana asleep since 315 s, with no alarm for me", Needs.asleep_of(sleeper, "7"),
		{"since": 315, "alarm": null})
	_claim("commute sleeper: I am awake", Needs.asleep_of(sleeper, "8"), {})
	var energy := _fixture(directory, "market-town-food-energy")
	_claim("food energy (schema 2): my reserve as the owner disclosed it, tiredness as before",
		Needs.own_needs(energy), [
		{"need": "hunger", "word": "ok", "level": -1, "reserve": {"available_kcal": 1346,
			"capacity_kcal": 2000, "use_kcal_per_world_day": 2000, "bar": 673, "maximum": 1000}},
		{"need": "tiredness", "word": "tired", "level": 812}])
	# ARC-401: the level (950) would be `famished`; the word and `felt` are the feeling's, and `felt_hunger` is
	# a number of the record that is no row of its own.
	var swell := _fixture(directory, "felt-hunger")
	_claim("felt hunger: one hunger row, in the feeling's word, with the reserve",
		Needs.feeling_rows(swell).map(func(r: Dictionary) -> Array:
			return [r["need"], r["word"], r["level"], r.get("reserve", {}).get("available_kcal")]),
		[["hunger", "hungry", -1, 100], ["tiredness", "exhausted", 1000, null]])


func _fixture(directory: String, name: String) -> Observation:
	var parsed: Variant = JSON.parse_string(FileAccess.get_file_as_string(directory.path_join(name + ".json")))
	if typeof(parsed) != TYPE_DICTIONARY:
		_failures += 1
		print("[needs] FAIL %s: the fixture does not parse" % name)
		return Observation.new({"observer": ME, "at": 0, "entities": [], "events": []})
	return Observation.new(parsed)


func _nothing_disclosed() -> void:
	var bare := Observation.new({"observer": ME, "at": 0, "entities": [], "events": []})
	_claim("a frame with no pack: needs", Needs.own_needs(bare), [])
	_claim("a frame with no pack: next part", Needs.next_part(bare), {})
	_claim("a frame with no pack: lateness", Needs.lateness(bare), [])


## A schema-2 food-energy record (`ARC-370`), as `needs` discloses it, with the envelope's schema.
func _energy_frame(schema: Variant, food_energy: Variant, model: Variant = "food-energy") -> Observation:
	var record := {"component_type": "needs", "payload": {"hunger_model": model, "hunger": 250,
		"tiredness": 700, "words": {"hunger": "ok", "tiredness": "tired"}, "asleep": false,
		"food_energy": food_energy}}
	if schema != null:
		record["schema_version"] = schema
	return _observation([record])


func _good_reserve() -> Dictionary:
	return {"unit": "kcal", "available_kcal": 1500, "capacity_kcal": 2000, "use_kcal_per_world_day": 2000,
		"bar": {"value": 750, "maximum": 1000}, "replaces_need": "hunger"}


func _food_energy() -> void:
	_claim("schema 2 food energy: the reserve replaces its need's row; tiredness reads as before",
		Needs.own_needs(_energy_frame(2, _good_reserve())), [
		{"need": "hunger", "word": "ok", "level": -1, "reserve": {"available_kcal": 1500,
			"capacity_kcal": 2000, "use_kcal_per_world_day": 2000, "bar": 750, "maximum": 1000}},
		{"need": "tiredness", "word": "tired", "level": 700}])
	_claim("schema 2 unitless reads as schema 1", Needs.own_needs(_energy_frame(2, null, "unitless")), [
		{"need": "hunger", "word": "ok", "level": 250},
		{"need": "tiredness", "word": "tired", "level": 700}])
	_claim("schema 3 (ARC-375: 2 plus portions) reads as schema 2", Needs.own_needs(_energy_frame(3, _good_reserve())), [
		{"need": "hunger", "word": "ok", "level": -1, "reserve": {"available_kcal": 1500,
			"capacity_kcal": 2000, "use_kcal_per_world_day": 2000, "bar": 750, "maximum": 1000}},
		{"need": "tiredness", "word": "tired", "level": 700}])
	_claim("an unknown schema reads nothing", Needs.own_needs(_energy_frame(4, _good_reserve())), [])
	_claim("a record with no schema_version reads nothing (never a deficit bar)",
		Needs.own_needs(_energy_frame(null, _good_reserve())), [])
	_claim("an unknown model reads nothing", Needs.own_needs(_energy_frame(2, _good_reserve(), "kilojoule")), [])
	var tiredness_only := [{"need": "tiredness", "word": "tired", "level": 700}]
	var broken := {
		"a fractional kcal": {"available_kcal": 1500.5},
		"a negative kcal": {"available_kcal": -1},
		"a boolean kcal": {"available_kcal": true},
		"a string capacity": {"capacity_kcal": "2000"},
		"more available than capacity": {"available_kcal": 2001},
		"a zero capacity": {"capacity_kcal": 0},
		"another unit": {"unit": "kJ"},
		"a bar over its maximum": {"bar": {"value": 1001, "maximum": 1000}},
		"a bar with no maximum": {"bar": {"value": 10}},
		"no daily use": {"use_kcal_per_world_day": null},
	}
	for name in broken:
		var reserve := _good_reserve()
		reserve.merge(broken[name], true)
		_claim("malformed (%s): no reserve row and no deficit bar in its place" % name,
			Needs.own_needs(_energy_frame(2, reserve)), tiredness_only)
	_claim("a food-energy record with no reserve block: no reserve row",
		Needs.own_needs(_energy_frame(2, null)), [])


# PS-1 D-PS1-3 (T-10): a row carries the server's words per locale from the record's `felt` list, and a
# reader takes the matching offered locale, else English, else the slugs; the client catalogs hold no
# need words any more (one route). Under three-process the sleepiness row has no number (no bar).
func _felt() -> void:
	var felt := [
		{"state": "hunger", "word": "peckish", "band": 1, "bands": 4, "texts": {
			"en": {"state": "hunger", "word": "peckish"}, "zh_Hans": {"state": "饥饿", "word": "有点饿"}}},
		{"state": "sleepiness", "word": "drowsy", "band": 1, "bands": 5, "texts": {
			"en": {"state": "sleepiness", "word": "drowsy"}, "zh_Hans": {"state": "困意", "word": "有点困"}}}]
	var ana := _observation([{"component_type": "needs", "schema_version": 3, "payload": {"hunger_model": "unitless",
		"hunger": 450, "tiredness": 430, "words": {"hunger": "peckish", "sleepiness": "drowsy"},
		"sleepiness": {"kss_tenths": 58, "word": "drowsy"}, "tiredness_model": "three-process", "felt": felt}}])
	var rows := Needs.own_needs(ana)
	_claim("felt rows: the words map's needs, the sleepiness row without a bar",
		rows.map(func(r: Dictionary) -> Array: return [r["need"], r["word"], r["level"]]),
		[["hunger", "peckish", 450], ["sleepiness", "drowsy", -1]])
	_claim("felt rows in English", rows.map(func(r: Dictionary) -> Dictionary: return Needs.row_text(r, "en")),
		[{"need": "hunger", "word": "peckish"}, {"need": "sleepiness", "word": "drowsy"}])
	_claim("felt rows in zh-Hans, the server's words",
		rows.map(func(r: Dictionary) -> Dictionary: return Needs.row_text(r, "zh-Hans")),
		[{"need": "饥饿", "word": "有点饿"}, {"need": "困意", "word": "有点困"}])
	_claim("felt rows in a locale not offered read English", Needs.row_text(rows[0], "fr"),
		{"need": "hunger", "word": "peckish"})
	var old := Needs.own_needs(_observation([{"component_type": "needs", "schema_version": 1, "payload": {
		"hunger": 640, "tiredness": 120, "words": {"hunger": "hungry", "tiredness": "ok"}}}]))
	_claim("a record without felt reads its slugs, never a catalog word", Needs.row_text(old[0], "zh_Hans"),
		{"need": "hunger", "word": "hungry"})


# Red-team C1 on #848 (T-10): the HUD's rows come from every own record's `felt` — a fake second pack
# (`affect`) reaches them with no client edit; `needs` adds its level (a bar) to its own states; a `felt`
# list in somebody else's record is not mine.
func _felt_any_pack() -> void:
	var hunger := {"state": "hunger", "word": "peckish", "band": 1, "bands": 4, "texts": {
		"en": {"state": "Hunger", "word": "peckish"}}}
	var tense := {"state": "stress", "word": "tense", "band": 1, "bands": 3, "texts": {
		"en": {"state": "Stress", "word": "tense"}, "zh_Hans": {"state": "压力", "word": "紧张"}}}
	var obs := Observation.new({"observer": ME, "at": 0, "entities": [
		{"id": ME, "entity_type": "person", "components": [
			{"component_type": "needs", "schema_version": 3, "payload": {"hunger_model": "unitless", "hunger": 450,
				"tiredness": 300, "words": {"hunger": "peckish"}, "felt": [hunger]}},
			{"component_type": "affect", "schema_version": 1, "payload": {"felt": [tense]}}]},
		{"id": BOB, "entity_type": "person", "components": [
			{"component_type": "affect", "schema_version": 1, "payload": {"felt": [
				{"state": "stress", "word": "calm", "band": 0, "bands": 3, "texts": {}}]}}]},
	], "events": []})
	_claim("own felt: every own record's states, in record order",
		Needs.own_felt(obs).map(func(r: Dictionary) -> Array: return [r["need"], r["word"]]),
		[["hunger", "peckish"], ["stress", "tense"]])
	_claim("feeling rows: needs adds its level; the other pack's state has no bar",
		Needs.feeling_rows(obs).map(func(r: Dictionary) -> Array: return [r["need"], r["level"]]),
		[["hunger", 450], ["stress", -1]])
	_claim("the other pack's state in zh-Hans, the server's words",
		Needs.row_text(Needs.feeling_rows(obs)[1], "zh-Hans"), {"need": "压力", "word": "紧张"})
