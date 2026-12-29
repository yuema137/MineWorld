## Writing a text notice from the board, once for both reference clients (#1021, `clients/shared/TRADE.md` §5.7).
##
## A button of `MineWorldTrade.publishing_rows` opens the client's typed line twice: for the text, then for the
## minutes the notice stands. What was typed goes to `send`, a callable of the client's own `intents.gd`, which
## alone names the action and builds the request.
##
## Nothing typed is checked here: the server judges the length, the time and the number of posts, and its reason
## is shown by the client like every other answer. So that a refusal does not cost the player the text, a text is
## kept per topic until the world accepts a notice with it, and the next press opens the line with it.
class_name MineWorldNoticeForm
extends RefCounted

## The client's typed line.
var line: MineWorldLineInput
## `(affordance, {topic, text, minutes}) -> token`, "" when nothing was sent.
var send: Callable

## topic -> the text last entered for it that no accepted notice carried.
var _kept := {}
## token -> `{topic, text}` until the answer.
var _sent := {}


func _init(a_line: MineWorldLineInput, a_send: Callable) -> void:
	line = a_line
	send = a_send


## The player pressed `button` of a publishing row. One path; reads no verdict.
func write(button: Dictionary) -> void:
	var topic := String(button["fill"]["topic"])
	line.ask(MineWorldText.text("board.publish.text", {"topic": topic}), PackedStringArray(),
		func(said: String) -> void:
			_kept[topic] = said
			_ask_minutes(button, topic, said),
		String(_kept.get(topic, "")))


func _ask_minutes(button: Dictionary, topic: String, text: String) -> void:
	var least := str(button["minutes"][0])
	var most := str(button["minutes"][1])
	line.ask(MineWorldText.text("board.publish.minutes", {"least": least, "most": most}),
		PackedStringArray([least, most]),
		func(minutes: String) -> void:
			var token := String(send.call(button["affordance"], {"topic": topic, "text": text, "minutes": minutes}))
			if token != "":
				_sent[token] = {"topic": topic, "text": text})


## The world answered `token`: an accepted notice's text is no longer kept; any other answer leaves it.
func answered(token: String, result: Variant) -> void:
	if not _sent.has(token):
		return
	var asked: Dictionary = _sent[token]
	_sent.erase(token)
	var accepted: bool = result.has("accepted") if typeof(result) == TYPE_DICTIONARY else str(result) == "accepted"
	if accepted and _kept.get(asked["topic"]) == asked["text"]:
		_kept.erase(asked["topic"])


## Another world: its topics are other topics.
func reset() -> void:
	_kept.clear()
	_sent.clear()
