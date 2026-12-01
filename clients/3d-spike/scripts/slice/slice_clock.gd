## The world clock in the 3D slice (TW-e, SET-c): the world-time estimate fed from the link, the HUD's
## date and time and `Paused`, the sun rig following the disclosed sun, the host module and the World
## tab, and closing a world this client's launcher hosts (`clients/shared/WORLD_TIME.md` §6,
## `clients/shared/HOST.md` §§4–5). Kept out of `SliceMain`, which only calls it.
class_name SliceClock
extends Node

var world_time := MineWorldWorldTime.new()
var host_clock: MineWorldHostClock
## The single-player night fast-forward after `sleep-until` (N2, `HOST.md` §3.7).
var advance: MineWorldAdvance
var sun_rig: SliceSun
## Started by the local launcher (`--hosted-here`): closing stops the host unless kept running.
var hosted_here := false

var _settings: MineWorldSettingsStore
var _client: MineWorldClient = null
var _seen: MineWorldObservation = null
var _line: Label = null
var _closing_left := -1.0
## What a close shows while it drains (`_show_closing`); a check (`close_check.gd`) puts a failing one here to show
## that the close does not depend on it.
var closing_overlay: Callable
var _quitting := false
var _quit_code := 0
var _quit_began_ms := 0
var _closing_shown := false


func _init() -> void:
	closing_overlay = _show_closing


## Before the menu exists: the host module (with its token, if the launcher gave one) and the sun rig,
## found under `slice` by the names the probes also read: `Sun`, `SkyFill`, and the far field's
## `FarField`.
func setup(settings: MineWorldSettingsStore, slice: Node3D, environment: Environment, fixed: bool) -> void:
	_settings = settings
	hosted_here = OS.get_cmdline_user_args().has("--hosted-here")
	# Every window close comes here, hosted or not: the quit drains pipeline compilation first (#609).
	get_tree().auto_accept_quit = false
	host_clock = MineWorldHostClock.new()
	add_child(host_clock)
	host_clock.setup("http://" + SliceLink.address_from_args())
	advance = MineWorldAdvance.new()
	add_child(advance)
	advance.setup("http://" + SliceLink.address_from_args())
	sun_rig = SliceSun.new()
	add_child(sun_rig)
	sun_rig.setup(slice.get_node("Sun") as DirectionalLight3D, slice.get_node("SkyFill") as DirectionalLight3D,
		environment, fixed)
	sun_rig.far_field = slice.find_child("FarField", true, false) as Node3D


## The World tab, and Quit through `close_game`.
func attach_menu(menu: MineWorldSettingsMenu) -> void:
	menu.add_tab("ui.settings.tab.world", MineWorldWorldTab.new(menu, host_clock, advance))
	menu.quit_requested.connect(close_game)


## Once connected: the link's client feeds the estimate and the host module.
func attach_client(client: MineWorldClient, hud_line: Label) -> void:
	_client = client
	_line = hud_line
	advance.attach(client)
	client.welcomed.connect(func(_seat: String, _observer: String, world: Dictionary) -> void:
		world_time.on_welcome(world, Time.get_ticks_usec())
		host_clock.on_welcome(world))
	client.clock_changed.connect(func(at: int, time_scale: int, paused: bool) -> void:
		world_time.on_clock(at, time_scale, paused, Time.get_ticks_usec())
		host_clock.on_clock(at, time_scale, paused))


func _process(delta: float) -> void:
	if _closing_left >= 0.0:
		_closing_left -= delta
		if _closing_left < 0.0 or _client == null or not _client.is_seated():
			_closing_left = -1.0
			_close(0)
	if _client == null:
		return
	if _client.latest != null and _client.latest != _seen:
		_seen = _client.latest
		world_time.on_observation(_seen, Time.get_ticks_usec())
	if not world_time.anchored():
		return
	var shown := world_time.display_seconds(Time.get_ticks_usec())
	if _line != null:
		var line := MineWorldClockFormat.date_time(shown, world_time.date_at(shown))
		_line.text = line + "  " + MineWorldText.text("hud.paused") if world_time.paused() else line
	sun_rig.follow(world_time.sun_at(shown), world_time.phase_at(shown), world_time.has_calendar(), delta)


## Window close or the menu's Quit (HOST.md §5).
func close_game() -> void:
	if _quitting:
		_close(_quit_code)  # a second close: at once, once the closing has outlasted its cap
		return
	if not hosted_here or not host_clock.has_token():
		_close(0)
	elif _settings.settings.keep_running:
		_close(10)
	elif _closing_left < 0.0:
		host_clock.stop_world()
		_closing_left = MineWorldHostClock.WAIT_SECONDS
		closing_overlay.call_deferred()


## The quit itself, shown as closing: background pipeline compilation is drained first, at most
## `SliceQuit.CLOSE_LIMIT_MS`, because quitting with any queued can hang the exit (#609); a close always closes.
## Nothing that can fail runs before the quit is under way: the overlay is a deferred call of its own, so an
## error in it never stops the close (#657 review). A close requested again once the closing has lasted longer
## than its cap quits at once.
func _close(code: int) -> void:
	if _quitting:
		if Time.get_ticks_msec() - _quit_began_ms > SliceQuit.CLOSE_LIMIT_MS:
			await SliceQuit.now(get_tree(), code)
		return
	_quitting = true
	_quit_code = code
	_quit_began_ms = Time.get_ticks_msec()
	await SliceQuit.when_drained_closing(get_tree(), code, closing_overlay)


## A visible "Closing…" over everything, so a close that takes a moment never looks ignored.
func _show_closing() -> void:
	if _closing_shown:
		return
	_closing_shown = true
	var layer := CanvasLayer.new()
	layer.layer = 128
	var label := Label.new()
	label.text = MineWorldText.text("hud.closing")
	label.set_anchors_and_offsets_preset(Control.PRESET_CENTER)
	label.grow_horizontal = Control.GROW_DIRECTION_BOTH
	label.grow_vertical = Control.GROW_DIRECTION_BOTH
	layer.add_child(label)
	add_child(layer)


func _notification(what: int) -> void:
	if what == NOTIFICATION_WM_CLOSE_REQUEST:
		close_game()
