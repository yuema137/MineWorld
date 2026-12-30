## The single-player advance, asked for by a client (`clients/shared/HOST.md` §3.7, `server/PROTOCOL.md`
## §11.4, `ARC-374`): after the world accepts the player's `sleep-until`, the host is asked to run the night
## faster than wall time, and the player may ask for the same whenever they are asleep (`skip`); they may stop it; a reconnect asks how it ended and never asks again.
##
## Shares `MineWorldHostClock`'s rules: the token is read once from `MINEWORLD_ADMIN_TOKEN`, kept in memory
## and never printed; without it no `HTTPRequest` exists and nothing is sent. What it reports — running,
## ended, how — comes only from the server's answers; the world's time while it runs comes from `clock`
## frames, which the clients already show. It computes no instant, sends no world request and never
## re-sends a start: `operation` is generated here, once per start, and a reconnect only reads its status.
class_name MineWorldAdvance
extends Node

signal changed

## What a sleeper's own "Skip to when I wake" waits for (`PROTOCOL.md` §11.4 `until`).
const SLEEP := "sleep"
## How long a request may wait for an answer; how often a running advance's status is read.
const WAIT_SECONDS := 5.0
const POLL_SECONDS := 1.0
## The accepted action after which the host is asked to run on, and the stop adapter that request names
## (`PROTOCOL.md` §11.4 `until`): the sleep the player chose ends the advance.
const STARTS := {"sleep-until": SLEEP}
## The answers worded by their code (`ui.night.unavailable.<code>`); any other is `unreachable`.
const CODES := ["not_solo", "seat_mismatch", "other_controller_connected", "paused", "not_asleep", "busy",
	"unknown_adapter", "operation_conflict", "advance_in_progress", "unknown_operation", "unauthorized",
	"malformed", "world_stopped", "timeout", "unreachable"]

## `""` (none asked), `asking` (the start is in flight), `running`, `ended`, or `unavailable` (refused, or
## no admin capability: the player sleeps at the ordinary pace).
var state := ""
## The latest start's id (32 hexadecimal digits), "" before the first.
var operation := ""
## An ended advance's outcome (`woke`, `cancelled`, `disconnected`, `stopped`, `interrupted`, `failed`).
var outcome := ""
## The message key to show ("" for none).
var message := ""
## Whether the player is asleep, as their client was last told (`tell_asleep`).
var asleep := false
## Replaces the `HTTPRequest` when set (the check's seam), as `MineWorldHostClock.transport`.
var transport := Callable()

var _token := ""
var _base_url := ""
## The player's `MineWorldClient` (the protocol module's; typed `Node` so this module loads without it).
var _client: Node = null
var _http: HTTPRequest = null
var _in_flight := ""
var _waiting := 0.0
var _poll_left := -1.0
var _cancel_wanted := false
## Request tokens of accepted-to-be actions that start an advance → the adapter they name.
var _starting := {}


## Reads the token from the environment, once. `base_url` is `http://<the address the client joined>`.
func setup(base_url: String) -> void:
	_base_url = base_url
	_token = OS.get_environment("MINEWORLD_ADMIN_TOKEN")


func has_token() -> bool:
	return _token != ""


func is_running() -> bool:
	return state == "asking" or state == "running"


## Follows the player's own connection: an accepted `sleep-until` starts an advance for the seat it was
## sent from; a welcome (a resume after a drop) reads the advance's status by its id.
func attach(client: Node) -> void:
	_client = client
	client.submitted_request.connect(_on_submitted)
	client.resolved.connect(_on_resolved)
	client.welcomed.connect(func(_seat: String, _observer: String, _world: Dictionary) -> void: on_reconnected())


func _on_submitted(token: String, request: Dictionary) -> void:
	var type := String(request.get("action_type", ""))
	if STARTS.has(type):
		_starting[token] = STARTS[type]


func _on_resolved(token: String, _action_id: String, result: Dictionary) -> void:
	if not _starting.has(token):
		return
	var until: String = _starting[token]
	_starting.erase(token)
	if result.has("accepted") and _client != null:
		start(String(_client.get("seat")), until)


## Says whether the player is asleep, as the observation has it: a sleeper may `skip`, whatever put them to sleep.
func tell_asleep(now: bool) -> void:
	if asleep == now:
		return
	asleep = now
	changed.emit()


## Whether "Skip to when I wake" is shown: the player is asleep and no advance runs. Whether the host may do it is the
## host's to say (`start`'s answer).
func can_skip() -> bool:
	return asleep and _client != null and not is_running()


## "Skip to when I wake" (`ARC-414` D10): after any sleep, also one the player did not choose.
func skip() -> void:
	if can_skip():
		start(String(_client.get("seat")), SLEEP)


## Asks the host to run on until `until`'s state ends for `seat`'s Person, under a fresh operation id.
## Without the admin token nothing is sent and the player is told the night runs at the ordinary pace.
func start(seat: String, until: String) -> void:
	if is_running():
		return
	outcome = ""
	if not has_token():
		state = "unavailable"
		message = "ui.night.no_admin"
		changed.emit()
		return
	operation = Crypto.new().generate_random_bytes(16).hex_encode()
	state = "asking"
	message = "ui.night.asking"
	_cancel_wanted = false
	_send("POST", "/admin/advance", {"operation": operation, "seat": seat, "until": until})


## "Stop fast-forward": the host stops at the current instant and submits nothing — the player is still
## asleep. Sent after the request in flight, if one is.
func cancel() -> void:
	if not is_running():
		return
	if _in_flight != "":
		_cancel_wanted = true
		return
	_send("POST", "/admin/advance/%s/cancel" % operation, {})


## After a reconnect: how the advance asked for ended (a dropped sleeper ends it `disconnected`). Reads the
## status by id; never asks for a new advance.
func on_reconnected() -> void:
	if is_running() and _in_flight == "":
		_send("GET", "/admin/advance/" + operation, {})


func _send(method: String, path: String, body: Dictionary) -> void:
	_in_flight = method + " " + path
	_waiting = 0.0
	var headers := PackedStringArray(["Authorization: Bearer " + _token, "Content-Type: application/json"])
	var text := "" if method == "GET" else JSON.stringify(body)
	changed.emit()
	if transport.is_valid():
		transport.call(method, path, headers, text)
		return
	if _http == null:
		_http = HTTPRequest.new()
		_http.timeout = WAIT_SECONDS
		add_child(_http)
		_http.request_completed.connect(_on_completed)
	var verb := HTTPClient.METHOD_GET if method == "GET" else HTTPClient.METHOD_POST
	if _http.request(_base_url + path, headers, verb, text) != OK:
		answered(0, "")


func _on_completed(result: int, status: int, _headers: PackedStringArray, body: PackedByteArray) -> void:
	if result == HTTPRequest.RESULT_TIMEOUT:
		answered(-1, "")
		return
	answered(status if result == HTTPRequest.RESULT_SUCCESS else 0, body.get_string_from_utf8())


## The answer to the request in flight: `status` 0 is "no connection", -1 "no answer in time".
func answered(status: int, body: String) -> void:
	var asked := _in_flight
	_in_flight = ""
	var parsed: Variant = JSON.parse_string(body) if body != "" else null
	var view: Dictionary = parsed if typeof(parsed) == TYPE_DICTIONARY else {}
	if status == 200 and String(view.get("operation", "")) == operation:
		_show(view)
	elif asked == "POST /admin/advance":
		# The start was refused, or never answered: the player sleeps at the ordinary pace.
		state = "unavailable"
		message = "ui.night.unavailable." + _code(status, view)
	elif state == "running" and _code(status, view) == "unknown_operation":
		# The world has no record of it (an unsaved world that restarted): nothing will ever end it, so stop
		# reading — never poll forever (red-team #582 re-review N5).
		state = "ended"
		message = "ui.night.unavailable.unknown_operation"
	elif state == "running":
		# A status read or a cancel that failed (a reconnect in progress, say): keep reading.
		message = "ui.night.unavailable." + _code(status, view)
	if is_running():
		_poll_left = POLL_SECONDS
		if _cancel_wanted:
			_cancel_wanted = false
			cancel()
	changed.emit()


func _show(view: Dictionary) -> void:
	if String(view.get("state", "")) != "ended":
		state = "running"
		message = "ui.night.running"
		return
	state = "ended"
	outcome = String(view.get("outcome", ""))
	var reason := String(view.get("reason", ""))
	message = "ui.night.ended." + outcome + ("." + reason if reason != "" else "")


static func _code(status: int, view: Dictionary) -> String:
	if status == -1:
		return "timeout"
	var code := String(view.get("error", ""))
	return code if CODES.has(code) else "unreachable"


func _process(delta: float) -> void:
	tick(delta)


## Advances the waits by `delta` wall seconds: a request with no answer times out; a running advance's
## status is read every `POLL_SECONDS`. Wall time here paces requests only — never the world.
func tick(delta: float) -> void:
	if _in_flight != "":
		if transport.is_valid():
			_waiting += delta
			if _waiting >= WAIT_SECONDS:
				answered(-1, "")
		return
	if state == "running" and _poll_left >= 0.0:
		_poll_left -= delta
		if _poll_left < 0.0:
			_send("GET", "/admin/advance/" + operation, {})
