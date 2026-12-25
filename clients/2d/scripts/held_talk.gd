extends Node

## A typed line the world is not ready to hear yet (PR CC-d §4.4, Q-CCd-6 (A), `ARC-393`): the 2D client's
## half of the shared `MineWorldHeldLine` (`res://mineworld_hud/held_line.gd`).
##
## The menu greys `talk` from the offer alone, as it greys every unavailable offer (`menu.gd`). A line the
## player types for a person the newest observation offers talking to unavailable `busy` — that person or the
## player is still saying a line — is held and shown as waiting ("Waiting to say to Pia · Pia is still speaking
## until 7:42 PM"). The first observation whose offer to that person no longer says `busy` lets it go, and it is
## sent through `intents.compose` exactly as typed; whatever the server then answers is shown as every answer is
## (`app.gd` `_on_resolved`), a `busy` refusal included. Any other line is sent at once, as before.
##
## Nothing here evaluates a rule or reads a clock: the disclosed `speaking { until }` only words the waiting
## message. A held line is never replayed into a new connection: a drop forgets it, and says so.

const Intents := preload("res://scripts/intents.gd")
const Words := preload("res://scripts/hud/words.gd")

## A line was held: `{target, line}`.
signal held(record: Dictionary)
## A held line was let go and sent: `{target, line, token}`.
signal released(record: Dictionary)

var intents: Node
var toasts: CanvasLayer
var readers
var _held := MineWorldHeldLine.new(Intents.TALK)
var _latest: MineWorldObservation = null


## The player typed `line` for the offered `affordance` (the talk line's Enter, from the menu): held while the
## newest observation offers it `busy`, else composed and sent now.
func say(affordance: Dictionary, line: String) -> void:
	var target: Variant = affordance.get("target")
	if String(affordance.get("action_type", "")) == Intents.TALK and target != null \
			and _held.holds(_latest, String(target)):
		_held.hold(String(target), line)
		_tell_waiting(String(target))
		held.emit({"target": String(target), "line": line})
		return
	intents.compose(affordance, line)


## A newer observation: every held line it lets go is sent, on the offer it now makes (or, when it offers
## none, on the bare action against that person, for the server to answer).
func observe(observation: MineWorldObservation) -> void:
	_latest = observation
	for due: Dictionary in _held.due(observation):
		var offer: Dictionary = observation.affordance(Intents.TALK, due["target"])
		if offer.is_empty():
			offer = {"action_type": Intents.TALK, "target": due["target"]}
		var token: String = intents.compose(offer, due["line"])
		released.emit({"target": due["target"], "line": due["line"], "token": token})


## The connection dropped: every held line is forgotten, never sent, and each is told.
func drop() -> void:
	for gone: Dictionary in _held.clear():
		toasts.toast(_record("not-sent", gone["target"]),
			Words.text("ui.talk.not-sent", {"target": readers.person(gone["target"])}))


## Whether a line waits for `target` (the harness reports it).
func waiting(target: String) -> bool:
	return _held.waiting(target)


func _tell_waiting(target: String) -> void:
	var words: Dictionary = MineWorldHeldLine.waiting_words(_latest, target)
	var args: Dictionary = words["args"]
	args["target"] = readers.person(target)
	if args.has("who"):
		args["who"] = readers.person(String(args["who"]))
	toasts.toast(_record("waiting", target), Words.text(words["key"], args))


static func _record(kind: String, target: String) -> Dictionary:
	return {"kind": kind, "action_type": Intents.TALK, "target": target, "about": ""}
