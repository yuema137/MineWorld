## Every interaction request the 3D client sends (step-15 §4.4, D-16a-4).
##
## With `slice_link.gd`, which reports the body's strides as `move`, this is
## the only file of the client that names an action; the no-rule scan holds
## that (`tests/acceptance/tests/client_rules.rs`). It knows what a request is
## called and how its payload is shaped -- never whether it is allowed. A
## request is sent whatever the latest observation says about it, so the
## server, not the client, says why it cannot happen (`ADOPTION.md` §3.3).
##
## PR 16a: `talk`. S15 PR 12e adds kick, throw and shove here, and nowhere else
## (step-11 §22 SD-E6): each looks for the complete offer that matches and
## submits it unchanged; when none matches, it builds the same request by name
## and submits it anyway, so the server says why (`too_far_away`, `unavailable`).
## #1082 adds `invite` and `sleep`, composed from the typed line as the 2D client composes them.
## PR 16d sends every complete affordance a menu offers unchanged (`submit_offered`), naming none of them.
class_name SliceIntents
extends RefCounted

const TALK := "talk"
const KICK := "kick"
const THROW := "throw"
const SHOVE := "shove"
const WALK_TO := "walk-to"

## What the player types for an act chosen in a menu (#1082): the wording keys of the line's prompt and of its
## suggestions, as in the 2D client's `intents.gd`. What each payload holds is `compose`'s.
const INPUTS := {
	TALK: {"prompt": "ui.talk.prompt"},
	"invite": {"prompt": "ui.invite.prompt", "suggest": ["suggest.invite-kind"]},
	"sleep": {"prompt": "ui.prompt.sleep", "suggest": ["suggest.sleep.nap", "suggest.sleep.night"]},
}

## The acts whose payload the world fills in: without one the world refuses the act now, and there is nothing to send.
const FILLED_BY_WORLD := ["sleep-until"]
## The posture pack's two actions, the action types S34-e's shared chain is given (`MineWorldSitChain.new`), as
## the 2D client gives its own (`clients/2d/scripts/intents.gd`). The chain sends their offers as offered.
const SIT := "sit"
const STAND := "stand"

## How each request reads in a sentence ("can't talk to Alice Moreau"): the
## catalog key of its verb (S20; wording is the client's, `ADOPTION.md` §4). An
## action without an entry reads as its own name, made readable.
const VERBS := { TALK: "link.verb.talk", KICK: "link.verb.kick", THROW: "link.verb.throw",
	SHOVE: "link.verb.shove" }

## The verb as the log says it, in English whatever the language (INV-SET-6).
const LOG_VERBS := { TALK: "talk to", KICK: "kick", THROW: "throw", SHOVE: "shove" }


## The verb, as a catalog reference worded whenever the message holding it is rendered.
static func verb(action: String) -> Variant:
	return MineWorldText.ref(VERBS[action]) if VERBS.has(action) else MineWorldText.readable(action)


static func log_verb(action: String) -> String:
	return LOG_VERBS.get(action, action)


## A request that was not sent, because there is no connection. `request` is what [member _pending] would have noted.
signal unsent(request: Dictionary)

## token -> { "action", "target", "words" } for a talk, { "action", "target", "about" } for an offer
## sent as offered, until its answer arrives
var _pending := {}


## Notes `request` under the token its sending returned; says so when there was no connection to send it on.
func _note(client: MineWorldClient, tok: String, request: Dictionary) -> String:
	if tok != "":
		_pending[tok] = request
	elif not client.is_seated():
		unsent.emit(request)
	return tok


## Ask to talk to `target`. Returns the request's token.
func talk(client: MineWorldClient, target: String, utterance: String,
		actor_location: Dictionary) -> String:
	var tok := client.submit(TALK, target, { "utterance": utterance }, actor_location)
	return _note(client, tok, { "action": TALK, "target": target, "words": utterance })


## PR 16d: a complete affordance, sent exactly as the world offered it, whatever it said about it
## (`submit_affordance`, `ARC-34`). No action is named here: the affordance carries its own type.
func submit_offered(client: MineWorldClient, affordance: Dictionary, actor_location: Dictionary) -> String:
	var tok := client.submit_affordance(affordance, actor_location)
	return _note(client, tok, _request_of(affordance))


## What was being filled in for `affordance` when there was nobody left to send it to.
func given_up(affordance: Dictionary) -> void:
	unsent.emit(_request_of(affordance))


static func _request_of(affordance: Dictionary) -> Dictionary:
	var target: Variant = affordance.get("target")
	return { "action": String(affordance.get("action_type", "")), "target": "" if target == null else String(target),
		"about": SliceOfferMenu.about_of(affordance) }


## Whether this file composes an incomplete affordance of `action` from words the player types (`INPUTS`): talk
## (Q-16d-7, PR 16g1; sent by `talk`), invite and sleep (#1082). The seller actions are composed from the
## trade panel (`trades`); anything else incomplete is listed by the menus as not supported and never sent.
static func composes(action: String) -> bool:
	return INPUTS.has(action)


## Whether the world itself fills in `action`, so that an offer without a payload is a refusal, not a question.
static func filled_by_world(action: String) -> bool:
	return FILLED_BY_WORLD.has(action)


## Composes an act the player typed `said` for, exactly as typed, whatever the observation says about it. Minutes that
## are no number are 0, which the server refuses by its bound. Returns the token, or "" for another type.
func compose(client: MineWorldClient, affordance: Dictionary, said: String, actor_location: Dictionary) -> String:
	var payload: Dictionary
	match String(affordance.get("action_type", "")):
		"invite":
			payload = {"kind": said}
		"sleep":
			payload = {"for": said.to_int()}
		_:
			return ""
	var filled := affordance.duplicate()
	filled["payload"] = payload
	return submit_offered(client, filled, actor_location)


## S31-e: the seller actions this client composes from the trade panel, as the shared trade module reads
## them (`clients/shared/TRADE.md` §5.2): what the player supplies, the rows each serves, its button's words.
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
## module reads it: a text notice on a topic I may publish on, and following a topic or no longer (#1045).
const BOARD_INPUTS := {
	"publish-notice": {"ask": ["text", "minutes"], "row": ["topic"]},
	"subscribe": {"ask": [], "row": ["unfollowed"], "label": "board.follow"},
	"unsubscribe": {"ask": [], "row": ["followed"], "label": "board.unfollow"},
}


## Whether `action` is composed from the trade panel beside the menus.
static func trades(action: String) -> bool:
	return TRADE_INPUTS.has(action)


## Whether `action` is composed from the notice board (#1021).
static func posts(action: String) -> bool:
	return BOARD_INPUTS.has(action)


## Composes what the board asks for from its `input`: `{topic}` as the record names it, and for a notice
## `{text, minutes}` with the text as typed. The minutes as typed, in seconds (`MineWorldNoticeForm.seconds`). Sent whatever the observation says. Returns the token, or "" for another type.
func compose_board(client: MineWorldClient, affordance: Dictionary, input: Dictionary,
		actor_location: Dictionary) -> String:
	var action := String(affordance.get("action_type", ""))
	if not posts(action):
		return ""
	var payload := {"topic": input.get("topic")}
	if action == "publish-notice":
		payload["body"] = {"text": input.get("text", "")}
		payload["valid_for"] = MineWorldNoticeForm.seconds(String(input.get("minutes", "")))
	var tok := client.submit(action, affordance.get("target"), payload, actor_location)
	return _note(client, tok, {"action": action, "target": "", "about": ""})


## Composes a seller action from the trade panel's `input` `{item, price, shop}`: the item reference exactly
## as the world disclosed it, the parsed price, and `for: shop` when the row is the shop's (S31-e §5.6).
## Sent whatever the observation says; the server answers. Returns the token, or "" for another type.
func compose_trade(client: MineWorldClient, affordance: Dictionary, input: Dictionary,
		actor_location: Dictionary) -> String:
	var action := String(affordance.get("action_type", ""))
	if not trades(action):
		return ""
	var payload := {"item": input.get("item")}
	match action:
		"accept-proposal", "decline-proposal", "withdraw-proposal":
			# The proposal the answer row names, from the `proposals` record (S31-h §5.4).
			payload = {"proposal": int(input.get("proposal", 0))}
		"withdraw":
			pass
		_:
			payload["price"] = int(input.get("price", 0))
	if input.get("shop", false):
		payload["for"] = "shop"
	# The offer's own target: the seller for a price offer to a person, the buyer for an accept (S31-h).
	var target: Variant = affordance.get("target")
	var tok := client.submit(action, target, payload, actor_location)
	return _note(client, tok, {"action": action, "target": "" if target == null else String(target),
		"about": SliceThings.ref(input.get("item"))})


## The connection dropped: every unanswered request, forgotten and never resent (13b §4.6 point 5).
func drop_pending() -> Array:
	var unanswered := _pending.values()
	_pending.clear()
	return unanswered


## The request a token stands for, handed over once with its answer; {} for a
## token this file did not send.
func take(token: String) -> Dictionary:
	var req: Dictionary = _pending.get(token, {})
	_pending.erase(token)
	return req


## Whether the latest observation offers talking to `target` as available, and
## if not, the reason the world stated. Shown to the player; never used to
## decide whether to send.
static func talk_offered(obs: MineWorldObservation, target: String) -> bool:
	return obs == null or obs.may(TALK, target)


static func talk_reason(obs: MineWorldObservation, target: String) -> Variant:
	return obs.unavailable_reason(TALK, target) if obs != null else null


## Kick `object` -- the reference the world disclosed for it, unchanged.
## Target-less, the object in the payload (`bodies`' `kick { object }`).
## Returns the token.
func kick(client: MineWorldClient, object: Variant, actor_location: Dictionary) -> String:
	return _send(client, KICK, null, { "object": object }, SliceObjects.id_of(object), actor_location)


## Throw `object` toward `toward` (`{ x, y }`, integer millimetres in the
## thrower's place frame), or with `toward` null along the default line -- the
## complete form the world offers. Returns the token.
func throw(client: MineWorldClient, object: Variant, toward: Variant, actor_location: Dictionary) -> String:
	return _send(client, THROW, null, { "object": object, "toward": toward }, SliceObjects.id_of(object),
		actor_location)


## Ask the world to plan a walk to `to` (a `walk-to` destination, as the world reads it): the
## server routes, the body paces. A walk is no interaction, so it is not recorded in `sent`.
## Returns the token.
func walk_to(client: MineWorldClient, to: Dictionary) -> String:
	return client.submit(WALK_TO, null, {"to": to}, null)


## Shove `person`, with an empty payload. Returns the token.
func shove(client: MineWorldClient, person: String, actor_location: Dictionary) -> String:
	return _send(client, SHOVE, person, {}, person, actor_location)


## The request every interaction builds, as `{ action, target, payload }` --
## what it sends when no offer matches, and what a matching offer must equal.
static func built(action: String, target: Variant, payload: Dictionary) -> Dictionary:
	return { "action": action, "target": target, "payload": payload }


## The complete offer in `obs` that equals the request this file would build,
## or {}: the same action type, the same target and the same payload. For a
## thrown object only the default line (`toward` null) is ever offered.
static func matching_offer(obs: MineWorldObservation, request: Dictionary) -> Dictionary:
	if obs == null:
		return {}
	var target: Variant = request["target"]
	for offered in obs.complete_affordances(String(request["action"])):
		var against: Variant = offered.get("target")
		if (against == null) != (target == null):
			continue
		if target != null and String(against) != String(target):
			continue
		if _same(offered.get("payload"), request["payload"]):
			return offered
	return {}


## Whether a payload the world offered equals the one built here, value by value
## (an offered whole number arrives as a float and is the same integer).
static func _same(offered: Variant, ours: Variant) -> bool:
	if typeof(ours) == TYPE_DICTIONARY:
		if typeof(offered) != TYPE_DICTIONARY or (offered as Dictionary).size() != (ours as Dictionary).size():
			return false
		for k in ours:
			if not (offered as Dictionary).has(k) or not _same(offered[k], ours[k]):
				return false
		return true
	if ours == null or offered == null:
		return ours == null and offered == null
	if typeof(ours) in [TYPE_INT, TYPE_FLOAT] and typeof(offered) in [TYPE_INT, TYPE_FLOAT]:
		return float(ours) == float(offered)
	return String(ours) == String(offered)


## Every interaction the client built, in order, as `built` says it, with
## whether it went out as the world's offer: { action, target, payload, offered }.
var sent: Array = []


func _send(client: MineWorldClient, action: String, target: Variant, payload: Dictionary, about: String,
		actor_location: Dictionary) -> String:
	var request := built(action, target, payload)
	var offer := matching_offer(client.latest, request)
	var tok := ""
	if not offer.is_empty():
		tok = client.submit_affordance(offer, actor_location)
	else:
		tok = client.submit(action, target, payload, actor_location)
	var record := request.duplicate()
	record["offered"] = not offer.is_empty()
	sent.append(record)
	return _note(client, tok, { "action": action, "target": about })
