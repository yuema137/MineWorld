extends SceneTree

## The trade readers and the row model, headless, over hand-built frames (`clients/shared/TRADE.md` §§4–5;
## S31-e C2, C6).
##
##   godot --headless --path clients/shared --script res://checks/trade_check.gd
##
## The client's table uses neutral type names (`act-*`): the module matches offers to rows by the table's
## tags, never by a type it knows. Prints `[FAIL]` lines and `trade_check: PASS|FAIL`; exits non-zero on a
## failure.

const CROWN := {"name": "crown", "symbol": "cr", "exponent": 0, "symbol_at": "after"}
const INPUTS := {
	"act-list": {"ask": ["amount"], "row": ["held", "note"], "label": "trade.list"},
	"act-price": {"ask": ["amount"], "row": ["ask", "shelf"], "label": "trade.change-price"},
	"act-drop": {"ask": [], "row": ["ask", "shelf"], "label": "trade.withdraw"},
	"act-haggle": {"ask": ["amount"], "row": ["sale"]},
	"act-accept": {"ask": [], "row": ["incoming"], "label": "trade.accept"},
	"act-decline": {"ask": [], "row": ["incoming"], "label": "trade.decline"},
	"act-unoffer": {"ask": [], "row": ["outgoing"], "label": "trade.withdraw-offer"},
	"act-post": {"ask": ["text", "minutes"], "row": ["topic"], "label": "board.empty"},
	"act-follow": {"ask": [], "row": ["unfollowed"], "label": "board.follow"},
	"act-leave": {"ask": [], "row": ["followed"], "label": "board.unfollow"},
}
const NAMES := {"41": "Flowers", "42": "Scarf", "43": "Bread", "7": "Grace", "8": "Hana"}

var _fails := 0


## A stand-in for `MineWorldObservation`: the calls the module makes, over one frame.
class Seen:
	extends RefCounted
	var me := "1"
	var here := "3"
	var records := {}            ## id -> {component type -> payload}
	var offers: Array = []

	func observer() -> String:
		return me

	func place() -> String:
		return here

	func ids() -> PackedStringArray:
		return PackedStringArray(records.keys())

	func own_component(type: String) -> Dictionary:
		var payload: Variant = component_value(me, type)
		return payload if typeof(payload) == TYPE_DICTIONARY else {}

	func component_value(id: String, type: String) -> Variant:
		return records.get(id, {}).get(type)

	func affordances(action_type: String = "", target: Variant = null) -> Array:
		var out: Array = []
		for offered in offers:
			var at: Variant = offered.get("target")
			var against := "" if at == null else String(at)
			if action_type != "" and offered["action_type"] != action_type:
				continue
			if target != null and against != String(target):
				continue
			out.append(offered)
		return out


static func item(id: String) -> Dictionary:
	return {"entity": id, "entity_type": "item"}


func _init() -> void:
	MineWorldText.load_layers("")
	MineWorldText.set_language("en")
	var trade := MineWorldTrade.new(INPUTS, func(id: String) -> String: return NAMES.get(id, "something"),
		func(reason: Variant) -> String: return "refused " + JSON.stringify(reason))
	_sales(trade)
	_stall(trade)
	_shelf(trade)
	_board(trade)
	_publishing(trade)
	_following(trade)
	_writing(trade)
	_kept_text()
	_answers()
	_proposals(trade)
	_opened()
	print("trade_check: %s" % ("PASS" if _fails == 0 else "FAIL"))
	quit(0 if _fails == 0 else 1)


func _sales(trade: MineWorldTrade) -> void:
	var seen := Seen.new()
	var bread := {"action_type": "act-buy", "target": null, "available": true, "payload": {"item": item("43"), "price": 3}}
	var refused := {"action_type": "act-buy", "target": null, "available": false,
		"unavailable_reason": {"system": {"code": "insufficient-funds"}}, "payload": {"item": item("41"), "price": 450}}
	var unpriced := {"action_type": "act-other", "target": null, "available": true, "payload": {"object": "9"}}
	var grace := {"action_type": "act-buy", "target": "7", "available": true, "payload": {"item": item("41"), "price": 450.0}}
	var haggle := {"action_type": "act-haggle", "target": "7", "available": true}
	seen.offers = [bread, unpriced, refused, grace, haggle]
	var rows := trade.sale_rows(seen, "", CROWN)
	_check(rows.size() == 2, "one sale row per priced target-less offer, unpriced ones left out", str(rows.size()))
	if rows.size() == 2:
		_check(rows[0]["text"] == "Bread  ·  3 cr" and rows[0]["available"] == true, "a priced row in crowns", rows[0]["text"])
		_check(rows[0]["buttons"][0]["affordance"] == bread, "Buy carries the offer exactly as offered")
		_check(rows[1]["available"] == false and rows[1]["buttons"].size() == 1, "a refused offer is kept, still pressable")
		_check(String(rows[1]["text"]).contains("refused"), "a refused row carries the server's reason", rows[1]["text"])
	var hers := trade.sale_rows(seen, "7", CROWN)
	_check(hers.size() == 1 and hers[0]["amount"] == 450, "a person's priced offer, by target", str(hers))
	if hers.size() == 1:
		_check(hers[0]["buttons"].size() == 2 and hers[0]["buttons"][1]["fill"] == {"item": item("41")}
			and hers[0]["buttons"][1]["ask"] == PackedStringArray(["amount"]),
			"an incomplete offer tagged `sale` adds a button with the row's item", str(hers[0]["buttons"]))
	seen.records = {"7": {"asks": {"asks": [{"item": item("41"), "price": 450, "available": true},
		{"item": item("42"), "price": 12, "available": false}]}}}
	_check(trade.tag_of(seen, "7", CROWN) == "Flowers 450 cr · +1", "a seller's tag", trade.tag_of(seen, "7", CROWN))
	_check(trade.tag_of(seen, "8", CROWN) == "", "no asks, no tag")


func _stall(trade: MineWorldTrade) -> void:
	var seen := Seen.new()
	seen.records = {"1": {"asks": {"asks": [{"item": item("41"), "price": 450, "available": true}]},
		"holdings": {"held": [{"item": item("41"), "count": 2}, {"item": item("42"), "count": 1}]}}}
	var list := {"action_type": "act-list", "target": null, "available": true}
	var reprice := {"action_type": "act-price", "target": null, "available": true}
	var drop := {"action_type": "act-drop", "target": null, "available": true}
	seen.offers = [list, reprice, drop]
	var rows := trade.stall_rows(seen, CROWN)
	_check(rows.size() == 2, "one ask row and one held row (the asked kind is not offered twice)", str(rows.size()))
	if rows.size() == 2:
		_check(rows[0]["kind"] == "ask" and rows[0]["buttons"].size() == 2, "an ask row: change price, withdraw")
		_check(rows[0]["buttons"][0]["affordance"] == reprice and rows[0]["buttons"][0]["fill"] == {"item": item("41")},
			"change price fills the item reference as disclosed")
		_check(rows[1]["kind"] == "held" and rows[1]["item"] == "42" and rows[1]["buttons"][0]["affordance"] == list,
			"a held row: list it", str(rows[1]))
	seen.offers = []
	_check(trade.stall_rows(seen, CROWN).is_empty(), "no seller offers, no stall")


func _shelf(trade: MineWorldTrade) -> void:
	var seen := Seen.new()
	seen.records = {"3": {"shop": {"operator": {"entity": "20", "entity_type": "organization"},
		"listed": [{"item": item("43"), "price": 3, "in_stock": 6}]}}}
	seen.offers = [{"action_type": "act-list", "target": null, "available": true},
		{"action_type": "act-price", "target": null, "available": true}]
	var rows := trade.shelf_rows(seen, CROWN)
	_check(rows.size() == 2, "one shelf row and one note row", str(rows.size()))
	if rows.size() == 2:
		_check(rows[0]["kind"] == "shelf" and rows[0]["buttons"][0]["fill"] == {"item": item("43"), "shop": true},
			"a shelf row fills the shop side", str(rows[0]["buttons"]))
		_check(rows[1]["kind"] == "note" and rows[1]["buttons"][0]["ask"] == PackedStringArray(["item", "amount"]),
			"the note row asks for the item, then the amount", str(rows[1]["buttons"]))
	var lines := trade.shop_board(MineWorldTrade.listing_of(seen), CROWN)
	_check(lines == PackedStringArray(["Bread 3 cr"]), "the shop's board", str(lines))
	seen.records = {}
	_check(trade.shelf_rows(seen, CROWN).is_empty(), "no listing here, no shelf")


func _board(trade: MineWorldTrade) -> void:
	var seen := Seen.new()
	seen.records = {"1": {"notice-board": {"notices": [
		{"id": 1, "topic": "news.street", "publisher": "8", "body": {"text": "The market opens late."},
			"issued_at": 0, "valid_until": 60},
		{"id": 2, "topic": "prices.street", "publisher": "8", "body": {"prices": [{"item": "43", "price": 280, "basis": 6}]},
			"issued_at": 0, "valid_until": 999999}]}}}
	var rows := trade.board_rows(seen, CROWN, func(at: int) -> String: return "t%d" % at)
	# The first notice's valid_until is long past any clock: the record is the authority, so it is shown.
	_check(rows.size() == 2, "every notice the record holds is shown", str(rows.size()))
	if rows.size() == 2:
		_check(rows[0]["lines"] == PackedStringArray(["The market opens late."]), "a text body", str(rows[0]["lines"]))
		_check(rows[1]["lines"] == PackedStringArray(["Bread 280 cr (6 seen)"]), "a prices body in crowns", str(rows[1]["lines"]))
		_check(rows[1]["title"] == "prices.street  ·  Hana  ·  until t999999", "the title names the publisher", rows[1]["title"])
	_check(MineWorldTrade.has_board(seen), "a board is disclosed")
	seen.records = {}
	_check(not MineWorldTrade.has_board(seen) and trade.board_rows(seen, CROWN, func(at: int) -> String: return "").is_empty(),
		"no board record, no board")


## #926: a publisher reads the limit and their own posts from their `topics` record; nobody else does.
func _publishing(trade: MineWorldTrade) -> void:
	var clock := func(at: int) -> String: return "t%d" % at
	var seen := Seen.new()
	seen.records = {"1": {"topics": {"topics": [
		{"topic": "news.street", "per_day": 2, "may_publish": true, "issued": [30, 40, 50]},
		{"topic": "news.other", "per_day": 7, "may_publish": false},
		{"topic": "prices.street", "per_day": 5, "may_publish": true}]}}}
	var rows := trade.publishing_rows(seen, clock)
	_check(rows.map(func(r: Dictionary) -> String: return r["topic"]) == ["news.street", "prices.street"],
		"only the topics I may publish on", str(rows))
	if rows.size() == 2:
		_check(rows[0]["title"] == "news.street  ·  you may publish here", "the topic is named", rows[0]["title"])
		# Three posts under a limit of two (the record was made before a day passed): shown as they are.
		_check(rows[0]["lines"] == PackedStringArray(["At most 2 per person in any 24 hours",
			"Your last posts: t30,  t40,  t50"]), "the limit and my posts", str(rows[0]["lines"]))
		_check(rows[1]["lines"] == PackedStringArray(["At most 5 per person in any 24 hours",
			"You have not posted here yet"]), "no posts yet", str(rows[1]["lines"]))
	seen.records = {}
	_check(trade.publishing_rows(seen, clock).is_empty(), "no topics record, nothing said")


## #1045: every topic the world tells of, whether I follow it, and the one button that changes it.
func _following(trade: MineWorldTrade) -> void:
	var seen := Seen.new()
	_check(trade.following_rows(seen).is_empty(), "no topics record, no topics")
	seen.records = {"1": {"topics": {"topics": [
		{"topic": "news.street", "body": "text", "subscribed": false, "may_publish": false},
		{"topic": "prices.street", "body": "prices", "subscribed": true, "may_publish": true}]}}}
	_check(trade.following_rows(seen).all(func(r: Dictionary) -> bool: return r["buttons"].is_empty()), "no offer, no button")
	var follow := {"action_type": "act-follow", "target": null, "available": true}
	var leave := {"action_type": "act-leave", "target": null, "available": false, "unavailable_reason": "asleep"}
	seen.offers = [follow, leave]
	var rows := trade.following_rows(seen)
	_check(rows.map(func(r: Dictionary) -> String: return r["title"]) == ["news.street  ·  you do not follow this",
		"prices.street  ·  you follow this"], "all topics, in the record's order", str(rows))
	_check(rows.map(func(r: Dictionary) -> int: return r["buttons"].size()) == [1, 1], "one button each", str(rows))
	var button: Dictionary = rows[0]["buttons"][0]
	_check(button["affordance"] == follow and button["fill"] == {"topic": "news.street"} and button["label"] == "Follow",
		"the button carries the offer and the topic", str(button))
	_check(rows[1]["available"] == false and String(rows[1]["buttons"][0]["label"]).contains("refused"),
		"an unavailable offer keeps its button, with the reason", str(rows[1]))


## #1021: the button to write a notice, on a text topic I may publish on, while the world makes the offer.
func _writing(trade: MineWorldTrade) -> void:
	var clock := func(at: int) -> String: return "t%d" % at
	var seen := Seen.new()
	seen.records = {"1": {"topics": {"topics": [
		{"topic": "news.street", "body": "text", "valid_min": 3600, "valid_max": 7200, "per_day": 2, "may_publish": true},
		{"topic": "news.other", "body": "text", "per_day": 2, "may_publish": false},
		{"topic": "prices.street", "body": "prices", "per_day": 2, "may_publish": true}]}}}
	_check(trade.publishing_rows(seen, clock).all(func(r: Dictionary) -> bool:
		return r["buttons"].is_empty() and r["lines"].size() == 2), "no offer, no button and no word about one")
	var post := {"action_type": "act-post", "target": null, "available": true}
	seen.offers = [post]
	var rows := trade.publishing_rows(seen, clock)
	_check(rows.size() == 2 and rows[0]["buttons"].size() == 1, "one button on the text topic", str(rows))
	var button: Dictionary = rows[0]["buttons"][0]
	_check(button["affordance"] == post and button["fill"] == {"topic": "news.street"} and button["minutes"] == [60, 120],
		"the button carries the offer, the topic and the record's times", str(button))
	_check(rows[1]["buttons"].is_empty() and rows[1]["lines"][2] == "This client cannot write this kind of notice yet",
		"a prices topic says it cannot be written here", str(rows[1]))
	seen.offers = [{"action_type": "act-post", "target": null, "available": false, "unavailable_reason": "asleep"}]
	var refused: Dictionary = trade.publishing_rows(seen, clock)[0]
	_check(refused["available"] == false and refused["buttons"].size() == 1
		and String(refused["buttons"][0]["label"]).contains("refused"),
		"an unavailable offer keeps its button, with the reason", str(refused))


## A typed line that records what it is asked, so the form runs without a scene.
class Typed:
	extends MineWorldLineInput
	var opened_with := PackedStringArray()
	var done: Callable

	func ask(_prompt_text: String, _picks: PackedStringArray, on_done: Callable, initial: String = "") -> void:
		opened_with.append(initial)
		done = on_done


## #1021: a text is kept until the world accepts a notice with it, per topic, and goes with the world.
func _kept_text() -> void:
	var line := Typed.new()
	var sent: Array = []
	var form := MineWorldNoticeForm.new(line, func(_offered: Dictionary, input: Dictionary) -> String:
		sent.append(input)
		return "t%d" % sent.size())
	var a := {"affordance": {}, "fill": {"topic": "a"}, "minutes": [60, 120]}
	var b := {"affordance": {}, "fill": {"topic": "b"}, "minutes": [60, 120]}
	var type := func(button: Dictionary, text: String, minutes: String) -> String:
		form.write(button)
		var held := line.opened_with[-1]
		line.done.call(text)
		line.done.call(minutes)
		return held
	_check(type.call(a, " One ", "5") == "", "the first line opens empty")
	_check(sent == [{"topic": "a", "text": " One ", "minutes": "5"}], "sent as typed", str(sent))
	form.answered("t1", {"rejected": {"system": {"code": "x"}}})
	_check(type.call(b, "Other", "60") == "", "another topic has its own text")
	_check(type.call(a, "Two", "60") == " One ", "a refused text is offered again")
	form.answered("t9", {"accepted": {}})
	form.answered("t3", {"accepted": {}})
	_check(type.call(a, "Three", "60") == "", "an accepted text is gone")
	form.write(b)
	_check(line.opened_with[-1] == "Other", "an unanswered text is kept")
	form.reset()
	form.write(b)
	_check(line.opened_with[-1] == "", "another world, nothing kept")
	line.done = Callable()
	line.free()


## A hand-built `answer` row (S31-h's, §5.6) goes through the report like any other, with any buttons.
func _answers() -> void:
	var accept := {"action_type": "act-accept", "target": "8", "available": true}
	var decline := {"action_type": "act-decline", "target": "8", "available": false}
	var row := {"kind": "answer", "subject": "8", "item": "43", "text": "Hana offers 2 cr for Bread", "amount": 2,
		"available": null, "reason": null, "buttons": [
			{"label": "Accept", "affordance": accept, "fill": {"proposal": 5}, "ask": PackedStringArray()},
			{"label": "Decline", "affordance": decline, "fill": {"proposal": 5}, "ask": PackedStringArray()}]}
	var shown: Array = MineWorldTrade.report([row])
	_check(shown[0]["buttons"].size() == 2 and shown[0]["buttons"][1]["action_type"] == "act-decline"
		and shown[0]["buttons"][1]["complete"] == false, "an answer row reports both buttons", str(shown))


## S31-h §5.13: answer rows from the `proposals` record. An open incoming offer gets the accept targeted at
## its buyer (whose verdict the row shows) and the target-less decline, each filling the proposal; an open
## own offer gets the withdraw; a declined one is shown with no button.
func _proposals(trade: MineWorldTrade) -> void:
	var seen := Seen.new()
	var line := {"proposal": 11, "seller": "1", "buyer": {"entity": "8", "entity_type": "person"}, "item": item("43"),
		"price": 2, "ask": 3, "valid_until": 900, "status": "open", "for_shop": false}
	var mine := line.duplicate()
	mine.merge({"proposal": 12, "seller": "7", "buyer": {"entity": "1", "entity_type": "person"}}, true)
	var refused := mine.duplicate()
	refused.merge({"proposal": 13, "status": "declined"}, true)
	seen.records = {"1": {"proposals": {"incoming": [line], "outgoing": [mine, refused]}}}
	var accept := {"action_type": "act-accept", "target": "8", "available": false, "unavailable_reason": "busy"}
	var decline := {"action_type": "act-decline", "target": null, "available": true}
	var unoffer := {"action_type": "act-unoffer", "target": null, "available": true}
	var elsewhere := {"action_type": "act-accept", "target": "9", "available": true}
	seen.offers = [accept, decline, unoffer, elsewhere]
	var rows := trade.answer_rows(seen, CROWN, func(at: int) -> String: return "t%d" % at)
	_check(rows.size() == 3, "one incoming row and two outgoing rows", str(rows.size()))
	if rows.size() != 3:
		return
	_check(rows[0]["kind"] == "answer" and rows[0]["subject"] == "8" and rows[0]["available"] == false
		and String(rows[0]["text"]).contains("Hana offers 2 cr for Bread (ask 3 cr) · until t900")
		and String(rows[0]["text"]).contains("refused"), "an incoming offer, worded, with the accept's verdict", rows[0]["text"])
	_check(rows[0]["buttons"].size() == 2 and rows[0]["buttons"][0]["affordance"] == accept
		and rows[0]["buttons"][1]["affordance"] == decline and rows[0]["buttons"][0]["fill"] == {"proposal": 11},
		"accept for this buyer only, then decline, each filling the proposal", str(MineWorldTrade.report(rows)))
	_check(rows[1]["text"] == "Your offer: Bread 2 cr · valid until t900" and rows[1]["buttons"].size() == 1
		and rows[1]["buttons"][0]["affordance"] == unoffer and rows[1]["buttons"][0]["fill"] == {"proposal": 12},
		"my open offer can be withdrawn", str(rows[1]))
	_check(rows[2]["text"].begins_with("Declined") and rows[2]["buttons"].is_empty(), "a declined offer has no button",
		str(rows[2]))
	seen.records = {}
	_check(trade.answer_rows(seen, CROWN).is_empty(), "no record, no answer rows")


## A started unit (`ARC-375`): its portions left read from `opened-units`, worded beside its count in
## English and Chinese; a malformed entry is left out, so it never alters a count.
func _opened() -> void:
	var seen := Seen.new()
	seen.records = {"1": {"opened-units": {"opened": [
		{"item": item("43"), "left": 2, "of": 3},
		{"item": item("41"), "left": 3, "of": 3},
		{"item": item("42"), "left": 1.5, "of": 3},
	]}}}
	var opened := MineWorldTrade.opened_of(seen)
	_check(opened == {"43": {"left": 2, "of": 3}}, "only the well-formed started unit reads", JSON.stringify(opened))
	var words := MineWorldTrade.holding_words("Bread", 1, opened.get("43"))
	_check(words == "Bread × 1 (2 of 3 portions left)", "a started unit's row says its portions left", words)
	var whole := MineWorldTrade.holding_words("Scarf", 2, opened.get("42"))
	_check(whole == "Scarf × 2", "a kind with no started unit reads as before", whole)
	MineWorldText.set_language("zh_Hans")
	var chinese := MineWorldTrade.holding_words("面包", 1, opened.get("43"))
	_check(chinese == "面包 × 1（共 3 份，还剩 2 份）", "the row in Chinese", chinese)
	MineWorldText.set_language("en")
	_check(MineWorldTrade.opened_of(Seen.new()).is_empty(), "no record, nothing started")


func _check(ok: bool, what: String, detail: String = "") -> void:
	if not ok:
		_fails += 1
		print("[FAIL] %s  %s" % [what, detail])
