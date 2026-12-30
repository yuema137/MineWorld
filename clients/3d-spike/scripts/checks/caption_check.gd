extends SceneTree

## A line takes speaking time, in the 3D slice (PR CC-d §4.4, §5 c5; `ARC-393`), headless and deterministic:
##
##   godot --headless --path clients/3d-spike --script res://scripts/checks/caption_check.gd
##
## 1. The caption of a heard line (`ControlsHud.caption` with `SliceCaptionTime`) lasts max(events.bubble_min_seconds,
##    (until − at) ÷ time_scale) wall seconds within one 60 Hz frame, at scales 1 and 12 (mutant M-6(c): a caption
##    that does not divide by the scale fails the scale-12 cases); a line with no `until` keeps the caption's own
##    reading time. The minimum is read from the default pack's `renderer/godot.yaml` (2.5).
## 2. The talk line (`SliceTalkLine`, the shared `MineWorldHeldLine`) holds a line typed while the observation offers
##    talking `busy`, says so, and sends it once, exactly as typed, only when an observation re-offers talking; an
##    observation past the disclosed `until`, with the `speaking` record gone, that still offers `busy` sends
##    nothing. A line typed while talking is available, or unavailable for another reason, is sent at once.
##
## Prints `[FAIL] …` lines and `caption_check: PASS|FAIL`; exits non-zero on a failure.

const FRAME := 1.0 / 60.0
const ME := "9"
const PIA := "11"

var _fails := 0


## The link the talk line sends through, recorded: what it was asked to send and to say.
class FakeLink:
	extends SliceLink
	var talked: Array = []
	var held_words: Array = []

	func talk_to(target: String, utterance: String) -> String:
		talked.append({"target": target, "line": utterance})
		return "tok-%d" % talked.size()

	func say_held(target: String, words: Dictionary) -> void:
		held_words.append({"target": target, "key": words["key"], "args": words["args"]})

	func shown_label(id: String) -> Variant:
		return id


func _init() -> void:
	# Deferred: during _init the root is not yet in the tree, so a node added to it would not get its _ready.
	_run.call_deferred()


func _run() -> void:
	_check_captions()
	_check_talk_line()
	print("caption_check: %s" % ("PASS" if _fails == 0 else "FAIL"))
	await SliceQuit.when_drained(self, 0 if _fails == 0 else 1)


func _check_captions() -> void:
	var timing := SliceCaptionTime.from_pack(SlicePack.select())
	_check(timing.min_seconds == 2.5, "the default pack's events.bubble_min_seconds is read (2.5)",
		str(timing.min_seconds))
	# [world span (s), scale, expected wall seconds]
	for c in [[3, 1, 3.0], [75, 1, 75.0], [1, 1, 2.5], [60, 12, 5.0], [30, 12, 2.5], [120, 12, 10.0]]:
		var shown := _lifetime(timing.seconds(4000, 4000 + int(c[0]), int(c[1])), "Pia: hello")
		_check(absf(shown - float(c[2])) <= FRAME + 1e-6,
			"a %d s line at scale %d is captioned %.2f s (within a frame)" % [c[0], c[1], c[2]], "%.4f s" % shown)
	var text := "Pia: a line from before CC-d"
	var reading := clampf(ControlsHud.CAPTION_BASE + text.length() / ControlsHud.CAPTION_CPS,
		ControlsHud.CAPTION_MIN, ControlsHud.CAPTION_MAX)
	var old := _lifetime(timing.seconds(4000, null, 12), text)
	_check(absf(old - reading) <= FRAME + 1e-6, "a line with no until keeps the caption's reading time",
		"%.4f s vs %.4f s" % [old, reading])


## Wall seconds one caption shown for `seconds` stays, stepping 60 Hz frames.
func _lifetime(seconds: float, text: String) -> float:
	var hud := ControlsHud.new()
	hud.caption(text, seconds)
	var t := 0.0
	while not hud._captions.is_empty() and t < 200.0:
		t += FRAME
		hud._process(FRAME)
	hud.free()
	return t


func _check_talk_line() -> void:
	var link := FakeLink.new()
	link.client = MineWorldClient.new()
	link.client.state = MineWorldClient.State.SEATED
	var line := SliceTalkLine.new(link, null)
	root.add_child(link)
	root.add_child(line)   # entering the tree runs its _ready: the signals it listens to are connected

	link.client.latest = _seen(100, "busy", {PIA: 105})
	line._send("  hello, as typed  ", PIA)
	_check(link.talked.is_empty(), "a line typed while talk is offered busy is not sent")
	_check(not link.held_words.is_empty() and link.held_words.back()["key"] == "ui.talk.waiting-speaking"
		and link.held_words.back()["args"].get("who") == PIA,
		"it is shown as waiting, with who is still speaking", str(link.held_words))

	link.observed.emit(_seen(130, "busy", {}))
	_check(link.talked.is_empty(),
		"an observation past `until`, with no speaking record, but still offering busy, sends nothing")
	link.observed.emit(_seen(131, "", {}))
	_check(link.talked.size() == 1 and link.talked[0]["line"] == "  hello, as typed  " and link.talked[0]["target"] == PIA,
		"the observation that re-offers talk sends the held line exactly as typed", str(link.talked))
	link.observed.emit(_seen(132, "", {}))
	_check(link.talked.size() == 1, "it is sent once, never again")

	link.client.latest = _seen(140, "", {})
	line._send("now", PIA)
	_check(link.talked.size() == 2, "an available talk is sent at once")
	link.client.latest = _seen(141, "too_far_away", {})
	line._send("far", PIA)
	_check(link.talked.size() == 3, "a talk offered unavailable for another reason is sent at once")

	link.client.latest = _seen(150, "busy", {ME: 152})
	line._send("mine", PIA)
	_check(link.held_words.back()["key"] == "ui.talk.waiting-speaking-self",
		"while my own line is in flight the wording says so", str(link.held_words.back()))
	line._forget()
	link.observed.emit(_seen(160, "", {}))
	_check(link.talked.size() == 3 and link.held_words.back()["key"] == "ui.talk.not-sent",
		"a dropped connection forgets the held line, never sends it, and says so", str(link.held_words.back()))
	line.queue_free()
	link.queue_free()


## An observation at `at` offering talk to Pia (available when `reason` is "", else unavailable with it), with
## `speaking { until }` disclosed about each person `speaking` names.
func _seen(at: int, reason: String, speaking: Dictionary) -> MineWorldObservation:
	var here := {"place": {"entity": "1", "entity_type": "place"}, "local": {"x": 0, "y": 0, "z": 0}, "facing": null}
	var entities := []
	for id in [ME, PIA]:
		var components := []
		if speaking.has(id):
			components.append({"component_type": MineWorldHeldLine.SPEAKING, "entity": id, "schema_version": 1,
				"payload": {MineWorldHeldLine.UNTIL: speaking[id]}})
		entities.append({"id": id, "entity_type": "person", "location": here, "tags": [], "components": components})
	var offer := {"action_type": SliceIntents.TALK, "target": PIA, "available": reason == "",
		"unavailable_reason": null if reason == "" else reason}
	return MineWorldObservation.new({"observer": ME, "at": at, "self_location": here, "entities": entities,
		"relations": [], "events": [], "affordances": [offer]})


func _check(ok: bool, claim: String, detail: String = "") -> void:
	if ok:
		print("[PASS] " + claim)
	else:
		_fails += 1
		print("[FAIL] %s  %s" % [claim, detail])
