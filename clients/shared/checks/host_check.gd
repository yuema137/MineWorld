extends SceneTree

## The host module, headless, against a scripted transport (`clients/shared/HOST.md` §8; pr-tw-e-set-c
## AC-WC-7, -11, -12 at the module's seam).
##
##   godot --headless --path clients/shared --script res://checks/host_check.gd
##
## `MINEWORLD_ADMIN_TOKEN` is set and cleared by the check itself, to a value used nowhere else.

var _fails := 0
var _sent: Array = []
## The advance module's own trigger and stop adapter, read from it rather than spelled here: a client
## script names no action (I-S14-1, `tests/acceptance/tests/client_rules.rs`). Set in `_init` from
## `MineWorldAdvance.STARTS`, which the checks hold to exactly one entry.
var _starter := ""
var _until := ""


## The three signals and the seat `MineWorldAdvance.attach` reads from the protocol module's client, which this
## project does not carry.
class FakeClient extends Node:
	signal submitted_request(token: String, request: Dictionary)
	signal resolved(token: String, action_id: String, result: Dictionary)
	signal welcomed(seat: String, observer: String, world: Dictionary)
	var seat := ""


func _init() -> void:
	for starter in MineWorldAdvance.STARTS:
		_starter = String(starter)
		_until = String(MineWorldAdvance.STARTS[starter])
	_check(MineWorldAdvance.STARTS.size() == 1 and _starter != "" and _until != "",
		"advance: STARTS names exactly one trigger and its stop adapter (the checks below read it)")
	for problem in MineWorldText.load_layers("", PackedStringArray()):
		push_warning(problem)
	MineWorldText.set_language("en")
	_no_token()
	_pending_and_confirmed()
	_errors()
	_advance_without_token()
	_advance_runs_and_stops()
	_advance_refused_and_reconnected()
	_advance_follows_the_players_sleep()
	OS.set_environment("MINEWORLD_ADMIN_TOKEN", "")
	print("host_check: %s" % ("PASS" if _fails == 0 else "FAIL"))
	quit(0 if _fails == 0 else 1)


func _check(ok: bool, what: String) -> void:
	print("[%s] %s" % ["PASS" if ok else "FAIL", what])
	if not ok:
		_fails += 1


func _host(token: String) -> MineWorldHostClock:
	OS.set_environment("MINEWORLD_ADMIN_TOKEN", token)
	var host := MineWorldHostClock.new()
	host.setup("http://127.0.0.1:1")
	get_root().add_child(host)
	host.on_welcome({"at": 0, "time_scale": 12, "paused": false})
	return host


func _no_token() -> void:
	var host := _host("")
	host.set_paused(true)
	host.set_scale(24)
	host.stop_world()
	var requests := 0
	for child in host.get_children():
		requests += 1 if child is HTTPRequest else 0
	_check(not host.has_token() and requests == 0 and not host.is_pending(),
		"AC-WC-11: no token, no request and no HTTPRequest")
	host.free()


func _pending_and_confirmed() -> void:
	var host := _host("check-token-5a1d")
	_sent.clear()
	host.transport = func(method: String, path: String, headers: PackedStringArray, body: String) -> void:
		_sent.append([method, path, headers, body])
	host.set_paused(true)
	_check(_sent.size() == 1 and _sent[0][1] == "/admin/clock" and _sent[0][3] == "{\"paused\":true}"
		and Array(_sent[0][2]).has("Authorization: Bearer check-token-5a1d"), "the pause request and its bearer header")
	host.set_paused(true)
	_check(_sent.size() == 1, "a second command while one is pending is ignored")
	host.answered(200, "{}")
	_check(not host.paused and host.message == "ui.world.pending", "AC-WC-7: a 200 changes no state; pending")
	host.tick(5.1)
	_check(not host.paused and host.message == "ui.world.unconfirmed", "AC-WC-7: no frame in 5 s: unconfirmed")
	host.set_scale(24)
	host.answered(200, "{}")
	host.on_clock(100, 24, false)
	_check(host.time_scale == 24 and host.message == "" and host.day_length() == "1h",
		"the matching clock frame confirms")
	host.set_scale(24)
	host.answered(200, "{}")
	_check(host.message == "" and not host.is_pending(), "a value already in force is confirmed at once")
	host.set_scale(48)
	_check(_sent.size() == 3, "a scale the tab does not offer sends nothing")
	host.free()


func _errors() -> void:
	for pair in [[401, "unauthorized"], [400, "malformed"], [409, "fast_forward_solo_only"],
			[503, "world_stopped"], [0, "unreachable"]]:
		var host := _host("check-token-5a1d")
		host.transport = func(_m: String, _p: String, _h: PackedStringArray, _b: String) -> void: pass
		host.set_paused(true)
		host.answered(pair[0], "")
		_check(host.message == "ui.world.error." + pair[1] and not host.paused and not host.is_pending(),
			"AC-WC-12: %d is worded %s and reverts" % [pair[0], pair[1]])
		_check(MineWorldText.text(host.message) != host.message, "its words exist in the catalog")
		host.free()
	var host := _host("check-token-5a1d")
	host.transport = func(_m: String, _p: String, _h: PackedStringArray, _b: String) -> void: pass
	host.set_paused(true)
	host.tick(5.1)
	_check(host.message == "ui.world.error.timeout", "AC-WC-12: no answer in 5 s is a timeout")
	host.free()


func _advance(token: String) -> MineWorldAdvance:
	OS.set_environment("MINEWORLD_ADMIN_TOKEN", token)
	var advance := MineWorldAdvance.new()
	advance.setup("http://127.0.0.1:1")
	get_root().add_child(advance)
	return advance


func _status(operation: String, state: String, outcome := "", reason := "") -> String:
	var view := {"operation": operation, "seat": "carol", "until": _until, "state": state}
	if outcome != "":
		view["outcome"] = outcome
	if reason != "":
		view["reason"] = reason
	return JSON.stringify(view)


## N2-C4 item 6: without the admin token the player sleeps at the ordinary pace, told so by name.
func _advance_without_token() -> void:
	var advance := _advance("")
	advance.start("carol", _until)
	var requests := 0
	for child in advance.get_children():
		requests += 1 if child is HTTPRequest else 0
	_check(advance.state == "unavailable" and advance.message == "ui.night.no_admin" and requests == 0,
		"advance: no token, no request; the night is ordinary, said by name")
	advance.free()


## Start with a fresh 32-hex id, status by polling, "Stop fast-forward" deferred behind a poll in flight and
## sent as cancel, the ended status worded; nothing is sent after the end.
func _advance_runs_and_stops() -> void:
	var advance := _advance("check-token-5a1d")
	_sent.clear()
	advance.transport = func(method: String, path: String, headers: PackedStringArray, body: String) -> void:
		_sent.append([method, path, headers, body])
	advance.start("carol", _until)
	var op := advance.operation
	var body: Variant = JSON.parse_string(_sent[0][3]) if _sent.size() == 1 else null
	_check(_sent.size() == 1 and _sent[0][0] == "POST" and _sent[0][1] == "/admin/advance"
		and typeof(body) == TYPE_DICTIONARY and body == {"operation": op, "seat": "carol", "until": _until}
		and op.length() == 32 and op.is_valid_hex_number() and Array(_sent[0][2]).has("Authorization: Bearer check-token-5a1d"),
		"advance: POST /admin/advance {operation (32 hex), seat, until}, no instant, with the bearer")
	_check(advance.state == "asking" and advance.is_running(), "advance: asking while the start is in flight")
	advance.start("carol", _until)
	_check(_sent.size() == 1, "advance: a second start while one runs sends nothing")
	advance.answered(200, _status(op, "running"))
	_check(advance.state == "running" and advance.message == "ui.night.running", "advance: running, from the answer")
	advance.tick(1.1)
	_check(_sent.size() == 2 and _sent[1][0] == "GET" and _sent[1][1] == "/admin/advance/" + op,
		"advance: a running advance's status is read by its id")
	advance.cancel()
	_check(_sent.size() == 2, "advance: a stop while a read is in flight waits for its answer")
	advance.answered(200, _status(op, "running"))
	_check(_sent.size() == 3 and _sent[2][0] == "POST" and _sent[2][1] == "/admin/advance/%s/cancel" % op,
		"advance: then \"Stop fast-forward\" is sent as cancel")
	advance.answered(200, _status(op, "ended", "cancelled"))
	_check(advance.state == "ended" and advance.outcome == "cancelled"
		and advance.message == "ui.night.ended.cancelled" and not advance.is_running(),
		"advance: cancelled, from the server's status")
	advance.tick(5.0)
	_check(_sent.size() == 3, "advance: nothing is sent after the end")
	advance.start("carol", _until)
	_check(_sent.size() == 4 and advance.operation != op, "advance: a new start has a fresh id")
	advance.free()


## A refused start is worded by its code; a reconnect reads the status by id and never asks again.
func _advance_refused_and_reconnected() -> void:
	var advance := _advance("check-token-5a1d")
	_sent.clear()
	advance.transport = func(method: String, path: String, headers: PackedStringArray, body: String) -> void:
		_sent.append([method, path, headers, body])
	advance.start("carol", _until)
	advance.answered(409, "{\"error\":\"other_controller_connected\",\"detail\":\"x\"}")
	_check(advance.state == "unavailable"
		and advance.message == "ui.night.unavailable.other_controller_connected"
		and MineWorldText.text(advance.message) != advance.message,
		"advance: Q-L4 A, another controller connected, worded by name")
	advance.start("carol", _until)
	var op := advance.operation
	advance.answered(200, _status(op, "running"))
	advance.on_reconnected()
	_check(_sent.size() == 3 and _sent[2][0] == "GET" and _sent[2][1] == "/admin/advance/" + op,
		"advance: a reconnect reads the status by id")
	advance.answered(200, _status(op, "ended", "disconnected"))
	_check(advance.message == "ui.night.ended.disconnected" and not advance.is_running(),
		"advance: the drop ended it disconnected; the night is not finished in the background")
	advance.on_reconnected()
	var posts := 0
	for sent in _sent:
		posts += 1 if sent[1] == "/admin/advance" else 0
	_check(_sent.size() == 3 and posts == 2, "advance: never re-submitted after a reconnect")
	advance.start("carol", _until)
	advance.answered(200, _status(advance.operation, "running"))
	advance.on_reconnected()
	advance.answered(404, "{\"error\":\"unknown_operation\"}")
	var sent_then := _sent.size()
	advance.tick(5.0)
	_check(not advance.is_running() and advance.message == "ui.night.unavailable.unknown_operation"
		and _sent.size() == sent_then, "advance: a world with no record of it ends the reading (N5)")
	for outcome in ["woke", "cancelled", "disconnected", "stopped", "interrupted", "failed"]:
		_check(MineWorldText.text("ui.night.ended." + outcome) != "ui.night.ended." + outcome,
			"advance: %s is worded" % outcome)
	for code in MineWorldAdvance.CODES:
		_check(MineWorldText.text("ui.night.unavailable." + code) != "ui.night.unavailable." + code,
			"advance: %s is worded" % code)
	advance.free()
	var host := _host("check-token-5a1d")
	host.transport = func(_m: String, _p: String, _h: PackedStringArray, _b: String) -> void: pass
	host.set_paused(true)
	host.answered(409, "{\"error\":\"advance_in_progress\"}")
	_check(host.message == "ui.world.error.advance_in_progress", "the World tab names a running advance's 409")
	host.free()


## The player's own connection: an accepted `sleep-until` starts the advance for the seat it was sent from;
## a refused one, or another action, starts nothing.
func _advance_follows_the_players_sleep() -> void:
	var advance := _advance("check-token-5a1d")
	_sent.clear()
	advance.transport = func(method: String, path: String, headers: PackedStringArray, body: String) -> void:
		_sent.append([method, path, headers, body])
	var client := FakeClient.new()
	client.seat = "carol"
	advance.attach(client)
	client.submitted_request.emit("c1", {"action_type": _starter})
	client.resolved.emit("c1", "9", {"rejected": "Busy"})
	client.submitted_request.emit("c2", {"action_type": "another-action"})
	client.resolved.emit("c2", "10", {"accepted": {}})
	_check(_sent.is_empty(), "advance: a refused sleep-until or another action starts nothing")
	client.submitted_request.emit("c3", {"action_type": _starter})
	client.resolved.emit("c3", "11", {"accepted": {}})
	var body: Variant = JSON.parse_string(_sent[0][3]) if _sent.size() == 1 else {}
	_check(_sent.size() == 1 and body.get("seat") == "carol" and body.get("until") == _until,
		"advance: an accepted sleep-until asks for the advance of the player's seat")
	# "Skip to when I wake": only while the player is asleep and nothing runs, whatever put them to sleep.
	var skipper := _advance("check-token-5a1d")
	skipper.transport = advance.transport
	skipper.attach(client)
	_sent.clear()
	skipper.skip()
	_check(_sent.is_empty() and not skipper.can_skip(), "advance: nobody skips who is awake")
	skipper.tell_asleep(true)
	_check(skipper.can_skip(), "advance: a sleeper may skip")
	skipper.skip()
	body = JSON.parse_string(_sent[0][3]) if _sent.size() == 1 else {}
	_check(_sent.size() == 1 and body.get("seat") == "carol" and body.get("until") == _until and not skipper.can_skip(),
		"advance: skipping asks for the same advance, once")
	skipper.free()
	advance.free()
	client.free()
