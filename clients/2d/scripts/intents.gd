extends Node

## THE ONLY script that names an action type or submits a request (`ARC-47` R1, R2).
##
## Each composer says how to *ask* for an action — what its payload is made of — and nothing else.
## Whether the action exists, is available, is near enough or would succeed is the server's answer,
## read from the result; nothing here reads an affordance's verdict (R3), and nothing here refuses to
## send what the player chose. A request whose result never arrives is not resent: the server
## allocates identity, so a retry could do a thing twice (`INV-6`).
##
## A complete affordance is sent exactly as it was offered, through the shared module's
## `submit_affordance` (`ARC-34`); this file composes only the incomplete ones it knows (step-13
## §15.4 D-b-2). Every request carries `actor_location: null`: this client models no authoritative
## position (D-b-11, `PROTOCOL.md` §6.1).

## The action types this client composes. `scripts/check_client_rules.py` reads this list: no other
## script may hold one of these as a string literal.
const COMPOSED := ["move", "walk-to", "talk", "invite", "accept-invitation", "decline-invitation", "join-group-activity", "leave-group-activity", "sleep", "throw", "list-for-sale", "set-price", "withdraw", "propose-price", "accept-proposal", "decline-proposal", "withdraw-proposal", "publish-notice"]

## The seller actions this client composes from the trade panel (S31-e §5.4, `clients/shared/TRADE.md` §5.2):
## what the player supplies, which rows of the panel each serves, and the wording of its button. The shared
## trade module reads this table, so it names no action itself. Composed from the panel, not the menu.
const TRADE_INPUTS := {
	"list-for-sale": {"ask": ["amount"], "row": ["held", "note"], "label": "trade.list"},
	"set-price": {"ask": ["amount"], "row": ["ask", "shelf"], "label": "trade.change-price"},
	"withdraw": {"ask": [], "row": ["ask", "shelf"], "label": "trade.withdraw"},
	# S31-h §5.13: offer a price beside a buy row; answer an offer made to me; take back my own.
	"propose-price": {"ask": ["amount"], "row": ["sale"], "label": "trade.offer-price"},
	"accept-proposal": {"ask": [], "row": ["incoming"], "label": "trade.accept"},
	"decline-proposal": {"ask": [], "row": ["incoming"], "label": "trade.decline"},
	"withdraw-proposal": {"ask": [], "row": ["outgoing"], "label": "trade.withdraw-offer"},
}

## What this client composes from the notice board (#1021, `clients/shared/TRADE.md` §5.7), as the shared trade
## module reads it: a text notice on a topic I may publish on.
const BOARD_INPUTS := {
	"publish-notice": {"ask": ["text", "minutes"], "row": ["topic"]},
	"subscribe": {"ask": [], "row": ["unfollowed"], "label": "board.follow"},
	"unsubscribe": {"ask": [], "row": ["followed"], "label": "board.unfollow"},
}

## The posture actions the walk-then-sit chain names (S34-e §5.2, `clients/shared/sitting/sit_chain.gd`): both are
## complete offers, sent as offered; this file composes neither, and nothing reads their verdict here (R3).
const SIT := "sit"
const STAND := "stand"

## The composed action a typed line is said with: `held_talk.gd` holds a line while the world offers it
## `busy` (PR CC-d, Q-CCd-6 (A)) and, when it lets the line go, sends it through `compose` like any other.
const TALK := "talk"

## The one event type the client reads to draw (`scene/objects.gd`): the owner's statement that an
## object moved, with the path to play (`bodies`' `object-moved`, ARC-342). Named here, beside the
## action types, so no other script holds a world vocabulary literal.
const OBJECT_MOVED := "object-moved"

## What the player supplies for a composed type that needs more than a choice: a point on the floor
## (the walker asks), a line of text with the wording keys of its prompt and suggestions, or an aim —
## a floor point set on an offered complete affordance (`aim_throw`). A `suggest` is one key, or a
## list of keys (each a suggestion, or several separated by commas).
const INPUTS := {
	"move": {"point": true},
	"walk-to": {"point": true},
	"throw": {"aim": true},
	"talk": {"prompt": "ui.talk.prompt"},
	"invite": {"prompt": "ui.invite.prompt", "suggest": "suggest.invite-kind"},
	"sleep": {"prompt": "ui.prompt.sleep", "suggest": ["suggest.sleep.nap", "suggest.sleep.night"]},
}

## The acts whose payload the world fills in: without one the world refuses the act now, and there is nothing to send.
const FILLED_BY_WORLD := ["sleep-until"]

## The link whose `MineWorldClient` the requests go through.
var link: Node

## token → `{action_type, target, about}`: what was asked for, until the world answers it. A move is
## the walker's and is not kept here.
var pending: Dictionary = {}


## Asks to stand at `local` (integer millimetres, `+y` north) in `place`, facing `yaw_mdeg`
## (`PROTOCOL.md` §6.2). Returns the request's token, or "" when there is no seat to ask from.
func move(place: String, local: Dictionary, yaw_mdeg: Variant) -> String:
	var to := MineWorldSpace.location(place, local, yaw_mdeg)
	return link.client.submit("move", null, {"to": to})


## Why the world takes no step from the player now, whichever way they would go: the reason on the `move` it offers
## them, or null (`ARC-414`). Read before the body is drawn moving, never worked out here.
static func why_not_move(observation: MineWorldObservation) -> Variant:
	return observation.unavailable_reason("move") if observation != null else null


## Asks to walk to `destination` — `{place: <Location>}` or `{person: <PersonId>}` — the server
## planning the route and walking it (`ADOPTION.md` §4.2, `ARC-75`, `ARC-391`). Returns the token, or "".
func walk_to(destination: Dictionary) -> String:
	return link.client.submit("walk-to", null, {"to": destination})


## Whether this client knows how to ask for an incomplete affordance of `action_type` from the menu.
func composes(action_type: String) -> bool:
	return COMPOSED.has(action_type) and not TRADE_INPUTS.has(action_type) and not BOARD_INPUTS.has(action_type)


## Whether `action_type` is composed from the trade panel beside the menu (S31-e).
func trades(action_type: String) -> bool:
	return TRADE_INPUTS.has(action_type)


## Whether `action_type` is composed from the notice board (#1021).
func posts(action_type: String) -> bool:
	return BOARD_INPUTS.has(action_type)


## Whether the world itself fills in `action_type`, so that an offer without a payload is a refusal, not a question.
func filled_by_world(action_type: String) -> bool:
	return FILLED_BY_WORLD.has(action_type)


## What the player supplies for `action_type`: `{}` (nothing: a choice is enough), `{point: true}`, or
## `{prompt, suggest?}` for a typed line.
func input_for(action_type: String) -> Dictionary:
	return INPUTS.get(action_type, {})


## The offered target-less `walk-to`, which "walk to <person>" asks for (D-b-3), or `{}` when the
## world offers no walking.
func offered_walk(observation: MineWorldObservation) -> Dictionary:
	return observation.affordance("walk-to", "")


## Sends a complete affordance exactly as it was offered, whatever the world said about it.
func submit_offered(affordance: Dictionary) -> String:
	var token: String = link.client.submit_affordance(affordance)
	_remember(token, affordance)
	return token


## Sends an offered complete affordance aimed at `local` (`{x, y}`, integer millimetres of the
## observer's place frame): the offer's payload, its object reference unchanged, with `toward` set
## (ARC-342, Q-13d-2). The point is sent as clicked; whether it can be thrown there, and where the
## object lands, is the server's answer. Returns the token, or "".
func aim_throw(affordance: Dictionary, local: Dictionary) -> String:
	if typeof(affordance.get("payload")) != TYPE_DICTIONARY:
		return ""
	var aimed := affordance.duplicate(true)
	aimed["payload"]["toward"] = {"x": int(local.get("x", 0)), "y": int(local.get("y", 0))}
	return submit_offered(aimed)


## Composes and sends an incomplete affordance with the player's `input` (the typed line, or null; for a
## seller action, the trade panel's `{item, price, shop}`), sent exactly as given. Returns the token, or ""
## for a type this file does not compose here.
func compose(affordance: Dictionary, input: Variant) -> String:
	var action_type := String(affordance.get("action_type", ""))
	var payload: Dictionary
	match action_type:
		"list-for-sale", "set-price", "withdraw":
			# The item reference exactly as the world disclosed it; the price as the panel parsed it (S31-e §5.6).
			var given: Dictionary = input if typeof(input) == TYPE_DICTIONARY else {}
			payload = {"item": given.get("item")}
			if action_type != "withdraw":
				payload["price"] = int(given.get("price", 0))
			if given.get("shop", false):
				payload["for"] = "shop"
		"propose-price":
			# The item reference of the buy row and the typed price (S31-h §5.4); the target is the offer's.
			var given: Dictionary = input if typeof(input) == TYPE_DICTIONARY else {}
			payload = {"item": given.get("item"), "price": int(given.get("price", 0))}
		"accept-proposal", "decline-proposal", "withdraw-proposal":
			# The proposal the answer row names, from the `proposals` record (S31-h §5.4).
			var given: Dictionary = input if typeof(input) == TYPE_DICTIONARY else {}
			payload = {"proposal": int(given.get("proposal", 0))}
		"publish-notice":
			# The topic as the record names it and the text as typed (#1021). The minutes as typed, in seconds.
			payload = {"topic": input.get("topic"), "body": {"text": input.get("text", "")},
				"valid_for": MineWorldNoticeForm.seconds(String(input.get("minutes", "")))}
		"subscribe", "unsubscribe":
			# The topic as the record names it (#1045).
			payload = {"topic": input.get("topic")}
		"talk":
			payload = {"utterance": String(input)}
		"invite":
			payload = {"kind": String(input)}
		"accept-invitation", "decline-invitation", "join-group-activity", "leave-group-activity":
			payload = {}
		"sleep":
			# The minutes as typed; a line that is not a number is 0 and the server refuses it by its bound.
			payload = {"for": String(input).to_int()}
		_:
			return ""
	var token: String = link.client.submit(action_type, affordance.get("target"), payload)
	_remember(token, affordance, payload)
	return token


## What `token` asked for, forgotten as it is read; `{}` for a move or an unknown token.
func take(token: String) -> Dictionary:
	var asked: Dictionary = pending.get(token, {})
	pending.erase(token)
	return asked


## The connection dropped: every unanswered request, forgotten and never resent (§4.6 point 5).
func drop_pending() -> Array:
	var unanswered := pending.values()
	pending.clear()
	return unanswered


func _remember(token: String, affordance: Dictionary, sent: Variant = null) -> void:
	if token == "":
		return
	var about := ""
	var payload: Variant = affordance.get("payload") if sent == null else sent
	if typeof(payload) == TYPE_DICTIONARY:
		for value in payload.values():
			if typeof(value) == TYPE_DICTIONARY and typeof(value.get("entity")) == TYPE_STRING:
				about = value["entity"]
				break
	pending[token] = {"action_type": String(affordance.get("action_type", "")),
		"target": affordance.get("target"), "about": about}
