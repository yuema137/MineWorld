## Writing a text notice from the board, once for both reference clients (#1021, `clients/shared/TRADE.md` §5.7).
##
## A button of `MineWorldTrade.publishing_rows` opens the client's typed line twice: for the text, then for the
## minutes the notice stands. What was typed goes to `send`, a callable of the client's own `intents.gd`, which
## alone names the action and builds the request.
##
## Nothing typed is checked here: the server judges the length, the time and the number of posts, and its reason
## is shown by the client like every other answer. So that a refusal, an Esc or another question on the line does
## not cost the player the text, what was typed is kept per topic until the world accepts a notice with it, and the
## next press opens the line with it. A press while the line already asks for that text changes nothing.
class_name MineWorldNoticeForm
extends RefCounted

## The client's typed line.
var line: MineWorldLineInput
## `(affordance, {topic, text, minutes}) -> token`, "" when nothing was sent.
var send: Callable

## The most seconds a request can carry (`valid_for` is a u32 on the wire). A limit of the format, not of the world.
const MOST_SECONDS := 4294967295

## topic -> the text last typed for it that no accepted notice carried.
var _kept := {}
## The topic whose text the line asks for now, or "".
var _asking := ""
## Whether the line's question, for the text or for the minutes, is this form's.
var _ours := false
## topic -> the text the world accepted for it since its button was last pressed: posted, so not to be offered again.
var _posted := {}
## token -> `{topic, text}` until the answer.
var _sent := {}


func _init(a_line: MineWorldLineInput, a_send: Callable) -> void:
	line = a_line
	send = a_send
	line.left.connect(func(text: String) -> void:
		_ours = false
		if _asking != "":
			_keep(_asking, text)
			_asking = "")


## The player pressed `button` of a publishing row. One path; reads no verdict.
func write(button: Dictionary) -> void:
	var topic := String(button["fill"]["topic"])
	if topic == _asking and line.is_open():
		return
	_posted.erase(topic)
	line.ask(MineWorldText.text("board.publish.text", {"topic": topic}), PackedStringArray(),
		func(said: String) -> void:
			_keep(topic, said)
			_ask_minutes(button, topic, said),
		String(_kept.get(topic, "")))
	_asking = topic
	_ours = true


func _keep(topic: String, text: String) -> void:
	if _posted.get(topic) != text:
		_kept[topic] = text


func _ask_minutes(button: Dictionary, topic: String, text: String) -> void:
	var least := str(button["minutes"][0])
	var most := str(button["minutes"][1])
	line.ask(MineWorldText.text("board.publish.minutes", {"least": least, "most": most}),
		PackedStringArray([least, most]),
		func(minutes: String) -> void:
			var token := String(send.call(button["affordance"], {"topic": topic, "text": text, "minutes": minutes}))
			_kept[topic] = text
			if token != "":
				_sent[token] = {"topic": topic, "text": text})
	_ours = true


## The typed minutes in seconds, as a request carries them. A line that is no whole number, or one the request
## cannot carry, is 0, which the server refuses by its bound, in its own words.
static func seconds(minutes: String) -> int:
	var asked := minutes.to_int() * 60 if minutes.is_valid_int() and minutes.length() < 12 else 0
	return asked if asked >= 0 and asked <= MOST_SECONDS else 0


## The world answered `token`: an accepted notice's text is no longer kept; any other answer leaves it.
func answered(token: String, result: Variant) -> void:
	if not _sent.has(token):
		return
	var asked: Dictionary = _sent[token]
	_sent.erase(token)
	var accepted: bool = result.has("accepted") if typeof(result) == TYPE_DICTIONARY else str(result) == "accepted"
	if accepted:
		_posted[asked["topic"]] = asked["text"]
	if accepted and _kept.get(asked["topic"]) == asked["text"]:
		_kept.erase(asked["topic"])


## Another world: its topics are other topics, and a question open for the old one is closed.
func reset() -> void:
	_asking = ""
	if _ours and line.is_open():
		line.cancel()
	_kept.clear()
	_posted.clear()
	_sent.clear()
