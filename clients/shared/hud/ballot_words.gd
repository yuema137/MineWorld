## The words of an offer about a rule of the world, so that "yes" and "no" can be told apart.
##
## The world offers one entry for each choice on an open ballot, and one for each rule a ballot can be asked for. They
## have the same action type and no target; what differs is in the payload. What a ballot asks and what the rule is
## called stand in the observer's own `ballots` and `provisions` records. Nothing is worded that the world did not
## disclose, and nothing says which choice is better.
class_name MineWorldBallotWords
extends RefCounted


## The label of `affordance`, or "" when it is not about such a rule. `own` gives my own record of a component type,
## or null: the clients pass `MineWorldObservation.component_value` for the observer.
static func label(affordance: Dictionary, own: Callable) -> String:
	var offered: Variant = affordance.get("payload")
	if typeof(offered) != TYPE_DICTIONARY:
		return ""
	var asked: Dictionary = offered
	var code := String(affordance.get("action_type", ""))
	if asked.has("ballot") and asked.has("choice"):
		code += "." + str(asked["choice"])
		asked = _row(own.call("ballots"), "ballot", asked["ballot"])
	if asked.has("provision") and asked.has("change"):
		code += "." + str(asked["change"])
	if not MineWorldText.has("action." + code) or code == affordance.get("action_type"):
		return ""
	var id := str(asked.get("provision", ""))
	return MineWorldText.code("action", code,
		{"rule": str(_row(own.call("provisions"), "provision", id).get("title", MineWorldText.readable(id)))})


## The one of `rows` whose `key` is `value`, or {}.
static func _row(rows: Variant, key: String, value: Variant) -> Dictionary:
	for row: Variant in rows if typeof(rows) == TYPE_ARRAY else []:
		if typeof(row) == TYPE_DICTIONARY and str(row.get(key)) == str(value):
			return row
	return {}
