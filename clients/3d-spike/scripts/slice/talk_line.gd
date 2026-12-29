## The 3D client's talk line (PR 16g1): E facing a person, or "talk" in their menu, opens the shared
## typed line (`MineWorldLineInput`, `res://mineworld_hud`) with "Say to {name}:"; Enter sends exactly
## what was typed to that person, Esc sends nothing.
##
## The person is pinned when the line opens (D-3DS-3): the camera may turn while the player types and
## the line still goes to whom they asked. Nothing typed is checked and nothing about the person is
## re-evaluated when it is sent — whether they are near enough, and whether the words are acceptable,
## is the server's answer (`too_far_away`, a refused utterance), shown like every other answer.
##
## A line takes speaking time (PR CC-d §4.4, Q-CCd-6 (A)): while the newest observation offers talking to
## that person unavailable `busy` — they or the player are still saying a line — the typed line is held by the
## shared `MineWorldHeldLine` and shown as waiting, then sent exactly as typed at the first observation whose
## offer no longer says `busy`. Nothing here compares a time; a `busy` the server still answers is shown as
## every refusal is. A dropped connection forgets a held line and says so; when it ends for good the open line is closed
## too, and what was typed in it is said to be unsent. So are words sent while there is no connection.
##
## Opening and closing are signalled so `SliceMain` holds gameplay through its one input gate while the
## player types (D-3DS-5).
class_name SliceTalkLine
extends Node

signal opened
signal closed

var link: SliceLink
var line: MineWorldLineInput
## Whom the open line will be sent to; "" when it is closed.
var target := ""
## The token of the last line sent, for the probes ("" when nothing was sent yet).
var last_token := ""
## The act that what is typed will fill in; empty when it will be said to `target`.
var _filling := {}
## Whether the open question is one of this node's. The notice board asks through the same line, and keeps its own text.
var _asking := false
## Lines typed while the world says the floor is held (PR CC-d).
var held := MineWorldHeldLine.new(SliceIntents.TALK)


func _init(a_link: SliceLink, theme: Theme) -> void:
	link = a_link
	line = MineWorldLineInput.new(theme)
	line.name = "TalkLineInput"


func _ready() -> void:
	add_child(line)
	line.box().add_to_group(SliceHudPanel.OVER)
	line.opened.connect(func() -> void: opened.emit())
	line.left.connect(func(_text: String) -> void: _asking = false)
	line.closed.connect(func() -> void:
		target = ""
		closed.emit())
	link.wants_words.connect(open_for)
	link.wants_line.connect(ask_for)
	link.observed.connect(_release)
	if link.client != null:
		link.client.reconnecting.connect(func(_attempt: int) -> void: _forget())
		link.client.disconnected.connect(func(_reason: String) -> void:
			_forget()
			_close_at_the_end())


## Opens the line for `who`, pinned.
func open_for(who: String) -> void:
	target = who
	_filling = {}
	line.ask(MineWorldText.text("ui.talk.prompt", {"target": link.shown_label(who)}), PackedStringArray(),
		_send.bind(who))
	_asking = true


## Opens the line for an act chosen in a menu other than talk: its prompt and suggestions are `SliceIntents.INPUTS`'.
## The affordance is pinned as talk's person is, and what is typed is sent as typed.
func ask_for(affordance: Dictionary) -> void:
	_filling = affordance
	var input: Dictionary = SliceIntents.INPUTS[String(affordance["action_type"])]
	var who: Variant = affordance.get("target")
	var suggestions := PackedStringArray()
	for key: String in input["suggest"]:
		for one in MineWorldText.text(key).split(","):
			suggestions.append(one.strip_edges())
	line.ask(MineWorldText.text(input["prompt"], {} if who == null else {"target": link.shown_label(who)}), suggestions,
		func(said: String) -> void:
			last_token = link.intents.compose(link.client, affordance, said, link.actor_location()))
	target = "" if who == null else String(who)
	_asking = true


func is_open() -> bool:
	return line.is_open()


func cancel() -> void:
	line.cancel()


func _send(said: String, who: String) -> void:
	if link.client != null and not link.client.is_seated():
		_not_said(who)
		return
	var latest: MineWorldObservation = link.client.latest if link.client != null else null
	if held.holds(latest, who):
		held.hold(who, said)
		link.say_held(who, MineWorldHeldLine.waiting_words(latest, who))
		return
	last_token = link.talk_to(who, said)


## A newer observation: each held line it lets go is sent, exactly as typed.
func _release(obs: MineWorldObservation) -> void:
	for due: Dictionary in held.due(obs):
		last_token = link.talk_to(due["target"], due["line"])


func _forget() -> void:
	for gone: Dictionary in held.clear():
		_not_said(gone["target"])


## There is nobody left to send the open line to.
func _close_at_the_end() -> void:
	var typed := _asking and line.typed().strip_edges() != ""
	var who := target
	line.cancel()
	if typed and _filling.is_empty():
		_not_said(who)
	elif typed:
		link.intents.given_up(_filling)


func _not_said(who: String) -> void:
	link.say_held(who, {"key": "ui.talk.not-sent", "args": {"target": who}})
