extends SceneTree

## A line takes speaking time, in the 2D client (PR CC-d §4.4, §5 c5; `ARC-393`), headless and deterministic:
##
##   godot --headless --path clients/2d --script res://scripts/harness/speech_check.gd
##
## 1. The bubble (`scene/speech.gd`, the shared `MineWorldLineTime`) lasts max(bubble_min_seconds, (until − at)
##    ÷ time_scale) wall seconds within one frame, at scales 1 and 12 (mutant M-6(c): a bubble that does not
##    divide by the scale fails the scale-12 cases), and `bubble_seconds` for a fact with no `until`. The clock
##    is stepped by hand, a 60 Hz frame at a time; the fact is built from the default pack's own events table,
##    so this script names no event type and no payload field (R8).
## 2. A typed line (`held_talk.gd`, the shared `MineWorldHeldLine`) is held while the observation offers talking
##    `busy`, and is sent — once, exactly as typed — only by an observation that re-offers talking. An
##    observation whose clock is past the disclosed `until`, with the `speaking` record gone, but whose offer
##    still says `busy`, sends nothing: the client compares no time. Any other line is sent at once, as before.
##
## Prints `[FAIL] …` lines and `speech_check: PASS|FAIL`; exits non-zero on a failure.

const Speech := preload("res://scripts/scene/speech.gd")
const HeldTalk := preload("res://scripts/held_talk.gd")
const Intents := preload("res://scripts/intents.gd")
const Presentation := preload("res://scripts/presentation.gd")

const FRAME := 1.0 / 60.0
const ME := "9"
const PIA := "11"

var _fails := 0
## The fake wall clock speech.gd reads, in seconds.
var _t := 0.0


## The people a bubble is drawn over: everyone is drawn, at the origin.
class FakePeople:
	extends Node

	func figure_at(_id: String) -> Variant:
		return Vector2.ZERO

	func drawn_height_px(_id: String) -> float:
		return 40.0


## What `held_talk.gd` sends through and shows: every compose and every toast, recorded.
class FakeIntents:
	extends Node
	var composed: Array = []

	func compose(affordance: Dictionary, input: Variant) -> String:
		composed.append({"action_type": String(affordance.get("action_type", "")),
			"target": affordance.get("target"), "line": input})
		return "tok-%d" % composed.size()


class FakeToasts:
	extends CanvasLayer
	var shown: Array = []

	func toast(record: Dictionary, said: String, _button: String = "", _press: Callable = Callable(),
			_seconds: float = 5.0) -> void:
		var r := record.duplicate()
		r["text"] = said
		shown.append(r)


class FakeReaders:
	extends RefCounted

	func person(id: String) -> String:
		return {"11": "Pia Stub", "9": "Stub Person"}.get(id, id)


func _init() -> void:
	MineWorldText.load_layers("", PackedStringArray(), true)
	MineWorldText.set_language("en")
	MineWorldText.set_clock(MineWorldSettings.ClockFormat.H24)
	_check_bubbles()
	_check_held_lines()
	print("speech_check: %s" % ("PASS" if _fails == 0 else "FAIL"))
	quit(0 if _fails == 0 else 1)


# --- 1. the bubble -----------------------------------------------------------------------------------------

func _check_bubbles() -> void:
	var presentation = Presentation.new()
	var pack := ProjectSettings.globalize_path("res://").path_join("../../presentation/mineworld-default/2D")
	presentation.load_pack(pack.simplify_path(), "")
	var minimum := float(presentation.setting(["events", "bubble_min_seconds"], -1.0))
	var fallback := float(presentation.setting(["events", "bubble_seconds"], -1.0))
	_check(minimum == 2.5, "the default pack's bubble_min_seconds is 2.5", str(minimum))
	var line := _bubble_entry(presentation)
	if line.is_empty():
		_fail("the default pack's events table names a bubble with an until field", "")
		return
	# [world span (s), scale, expected wall seconds]
	var cases := [
		[3, 1, 3.0], [75, 1, 75.0], [1, 1, 2.5],
		[60, 12, 5.0], [30, 12, 2.5], [120, 12, 10.0], [36, 12, 3.0],
		[3, 0, 3.0],
	]
	for c in cases:
		var shown := _lifetime(presentation, line, 100, 100 + int(c[0]), int(c[1]))
		_check(absf(shown - float(c[2])) <= FRAME + 1e-6,
			"a %d s line at scale %d stays %.2f s (within a frame)" % [c[0], c[1], c[2]], "%.4f s" % shown)
	var old := _lifetime(presentation, line, 100, null, 12)
	_check(absf(old - fallback) <= FRAME + 1e-6, "a fact with no until stays bubble_seconds (%.1f s)" % fallback,
		"%.4f s" % old)
	_check(absf(MineWorldLineTime.shown_seconds(100, 160, 12, 2.5, 6.0) - 5.0) < 1e-9,
		"the shared rule divides the span by the scale")


## The default pack's bubble entry that names an `until` field: `{type, text, who, until}`.
func _bubble_entry(presentation) -> Dictionary:
	var types: Variant = presentation.setting(["events", "types"], {})
	for type in types:
		var how: Dictionary = types[type]
		if String(how.get("show", "")) == "bubble" and how.has("until") and how.has("who"):
			return {"type": type, "text": how["text"], "who": how["who"], "until": how["until"]}
	return {}


## Wall seconds the bubble of one fact said from `at` until `until` stays, at `scale`: the fake clock steps a
## frame at a time until speech.gd drops it.
func _lifetime(presentation, line: Dictionary, at: int, until: Variant, scale: int) -> float:
	var speech = Speech.new()
	var people := FakePeople.new()
	speech.setup(people, FakeToasts.new(), presentation, Node2D.new())
	speech.time_scale = func() -> int: return scale
	speech.clock = func() -> float: return _t
	_t = 0.0
	var payload := {String(line["text"]): "hello there", String(line["who"]): {"entity": PIA}}
	if until != null:
		payload[String(line["until"])] = until
	var event := {"id": "e-%d-%s-%d" % [at, str(until), scale], "at": at, "event_type": line["type"],
		"subjects": [ME], "payload": {"payload": payload}}
	speech.present(MineWorldObservation.new(_frame(at, [], {}, [event])))
	if speech.shown != 1:
		_fail("the fact is drawn as a bubble", "shown %d" % speech.shown)
		return -1.0
	while not speech._bubbles.is_empty() and _t < 200.0:
		_t += FRAME
		speech._process(FRAME)
	speech.free()
	people.free()
	return _t


# --- 2. the held line ----------------------------------------------------------------------------------------

func _check_held_lines() -> void:
	var intents := FakeIntents.new()
	var toasts := FakeToasts.new()
	var held = HeldTalk.new()
	held.intents = intents
	held.toasts = toasts
	held.readers = FakeReaders.new()
	var talk := {"action_type": Intents.TALK, "target": PIA}

	# Pia is mid-line until 105: talking to her is offered busy. The typed line is held, and worded.
	held.observe(_seen(100, "busy", {PIA: 105}))
	held.say(talk, "  hello, as typed  ")
	_check(intents.composed.is_empty(), "a line typed while talk is offered busy is not sent")
	_check(held.waiting(PIA), "it is held for Pia")
	var told: Dictionary = toasts.shown.back() if not toasts.shown.is_empty() else {}
	_check(told.get("kind") == "waiting" and String(told.get("text", "")).contains("Pia Stub is still speaking until"),
		"it is shown as waiting, with who is still speaking until when", str(told))

	# The clock is past `until` and the `speaking` record is gone, but the offer still says busy: still held.
	held.observe(_seen(130, "busy", {}))
	_check(intents.composed.is_empty(),
		"an observation past `until`, with no speaking record, but still offering busy, sends nothing")

	# The world re-offers talk: sent once, exactly as typed.
	held.observe(_seen(131, "", {}))
	_check(intents.composed.size() == 1 and intents.composed[0]["line"] == "  hello, as typed  "
		and intents.composed[0]["target"] == PIA and intents.composed[0]["action_type"] == Intents.TALK,
		"the observation that re-offers talk sends the held line exactly as typed", str(intents.composed))
	held.observe(_seen(132, "", {}))
	_check(intents.composed.size() == 1 and not held.waiting(PIA), "it is sent once, never again")

	# Offered available: sent at once.
	held.say(talk, "now")
	_check(intents.composed.size() == 2 and intents.composed[1]["line"] == "now", "an available talk is sent at once")

	# Another refusal is the server's to give (AC-I5): sent at once.
	held.observe(_seen(140, "too_far_away", {}))
	held.say(talk, "far")
	_check(intents.composed.size() == 3, "a talk offered unavailable for another reason is sent at once")

	# Held, then the offer changes to another refusal: let go, for the server to answer.
	held.observe(_seen(150, "busy", {PIA: 152}))
	held.say(talk, "first")
	held.say(talk, "second")
	_check(intents.composed.size() == 3, "two lines typed while busy: nothing sent")
	held.observe(_seen(151, "too_far_away", {}))
	_check(intents.composed.size() == 4 and intents.composed[3]["line"] == "second",
		"the newer line replaces the waiting one, and is let go once the offer no longer says busy",
		str(intents.composed))

	# My own line holds the floor: worded as mine.
	held.observe(_seen(160, "busy", {ME: 163}))
	held.say(talk, "mine")
	told = toasts.shown.back()
	_check(String(told.get("text", "")).contains("you are still speaking until"),
		"while my own line is in flight the wording says so", str(told))

	# The connection drops: forgotten, never sent, and told.
	held.drop()
	held.observe(_seen(170, "", {}))
	_check(intents.composed.size() == 4, "a held line is never sent after a drop")
	_check(toasts.shown.back().get("kind") == "not-sent", "the drop is told", str(toasts.shown.back()))
	held.free()
	intents.free()
	toasts.free()


## An observation at `at` offering talk to Pia (available when `reason` is "", else unavailable with it), with
## `speaking { until }` disclosed about each person `speaking` names.
func _seen(at: int, reason: String, speaking: Dictionary) -> MineWorldObservation:
	var offer := {"action_type": Intents.TALK, "target": PIA, "available": reason == "",
		"unavailable_reason": null if reason == "" else reason}
	var about := {}
	for who in speaking:
		about[who] = [{"component_type": MineWorldHeldLine.SPEAKING, "entity": who, "schema_version": 1,
			"payload": {MineWorldHeldLine.UNTIL: speaking[who]}}]
	return MineWorldObservation.new(_frame(at, [offer], about, []))


func _frame(at: int, offers: Array, about: Dictionary, events: Array) -> Dictionary:
	var place := {"entity": "1", "entity_type": "place"}
	var here := {"place": place, "local": {"x": 0, "y": 0, "z": 0}, "facing": null}
	var entities := [{"id": "1", "entity_type": "place", "location": null, "tags": ["room"], "components": []}]
	for id in [ME, PIA]:
		var components: Array = [{"component_type": "display-name", "entity": id, "schema_version": 1,
			"payload": {"name": FakeReaders.new().person(id)}}]
		components.append_array(about.get(id, []))
		entities.append({"id": id, "entity_type": "person", "location": here, "tags": [], "components": components})
	return {"observer": ME, "at": at, "self_location": here, "entities": entities, "relations": [],
		"events": events, "affordances": offers}


func _check(ok: bool, claim: String, detail: String = "") -> void:
	if ok:
		print("[PASS] " + claim)
	else:
		_fail(claim, detail)


func _fail(claim: String, detail: String) -> void:
	_fails += 1
	print("[FAIL] %s  %s" % [claim, detail])
