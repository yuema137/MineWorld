class_name SliceNeedsHud
extends Node

## What the packs disclose about me, in the slice's HUD (S35 N-e, `pr-s35-ne-presentation.md` §4.4): how I feel,
## with a bar per need; that I am asleep; my next part of the day; and each lateness notice once.
##
## Words and numbers only. The rows are the shared reader's facts worded by the shared catalog, the same keys
## and arguments as the 2D panels (`clients/2d/scripts/hud/readers.gd`), so the two clients agree for the same
## observation (AC-S35-10). No threshold, no level arithmetic, no decision about sleep (I-Ne-1): a bar takes
## the disclosed level as its value and nothing else.

const BAR_X := 300.0
const BAR_Y_OFFSET := 7.0
const BAR_SIZE := Vector2(292, 8)
## The least space between a row's text and its bar.
const BAR_GAP := 16.0
## The brightness of the night view while I am asleep (the view dims; no time skip, step §6.5).
const ASLEEP_BRIGHTNESS := 0.6

var _hud: ControlsHud = null
var _env: Environment = null
var _link: SliceLink = null
var _latest: MineWorldObservation = null
var _lines: Array[Label] = []
var _bars := {}   ## line index -> ProgressBar, for a row that carries a level
var _wake_hint: Label = null
var _told := {}   ## lateness event ids already toasted: each fact is told once
var _advance: MineWorldAdvance = null
var _advance_told := ""   ## the advance message last toasted: each is told once


## `env` is the slice's environment: the view dims through its brightness while I sleep.
func attach(hud: ControlsHud, env: Environment) -> void:
	_hud = hud
	_env = env


## Renders every observation the link receives from now on.
func bind_link(link: SliceLink) -> void:
	_link = link
	link.observed.connect(refresh)


## The night's fast-forward (N2, `HOST.md` §3.7): each new message is toasted once, and while it runs the
## asleep line says how to wake up or stop it. Its progress is the HUD clock's, from `clock` frames.
func bind_advance(advance: MineWorldAdvance) -> void:
	_advance = advance
	advance.changed.connect(func() -> void:
		if advance.message != _advance_told:
			_advance_told = advance.message
			if _hud != null and advance.message != "" and advance.message != "ui.night.asking":
				_hud.toast(MineWorldText.text(advance.message))
		if _latest != null:
			_show_asleep(_latest))


func _notification(what: int) -> void:
	if what == NOTIFICATION_TRANSLATION_CHANGED and _latest != null:
		_render(_latest)


## Shows the observation's rows, and toasts each lateness fact not told before.
func refresh(obs: MineWorldObservation) -> void:
	_latest = obs
	_render(obs)
	for late in MineWorldNeeds.lateness(obs):
		var id: String = late["id"]
		if id == "" or _told.has(id):
			continue
		_told[id] = true
		if _hud != null:
			_hud.toast(_notice(late))


## The rows as the HUD shows them: `[{text, level}]`, `level` is -1 for a row without a bar. Static, so the
## parity probe builds the same rows without a HUD.
static func entries(obs: MineWorldObservation, place_of: Callable) -> Array:
	var out: Array = []
	var me := obs.observer()
	var records: Variant = obs.entity(me).get("components", [])
	if typeof(records) != TYPE_ARRAY:
		return out
	var felt_shown := false
	for record in records:
		if typeof(record) != TYPE_DICTIONARY or typeof(record.get("payload")) != TYPE_DICTIONARY:
			continue
		# How I feel: every own record's `felt` (any pack's), shown once where the first such record is —
		# or the needs record of a recording made before PS-1 (red-team C1 on #848).
		var feels: bool = typeof(record["payload"].get("felt")) == TYPE_ARRAY \
				or String(record.get("component_type", "")) == "needs"
		if feels and not felt_shown:
			felt_shown = true
			for need in MineWorldNeeds.feeling_rows(obs):
				# The server's words for the reader's language (PS-1 D-PS1-3): never translated here.
				var words := MineWorldNeeds.row_text(need, MineWorldText.language())
				if need.has("reserve"):
					# The owner's reserve (`ARC-370`): its kcal and its bar, shown as disclosed.
					var reserve: Dictionary = need["reserve"]
					words.merge({"available": reserve["available_kcal"], "capacity": reserve["capacity_kcal"],
						"use": reserve["use_kcal_per_world_day"]})
					out.append({"text": MineWorldText.text("ui.row.reserve", words), "level": reserve["bar"],
						"maximum": reserve["maximum"]})
				else:
					out.append({"text": MineWorldText.text("ui.row.need", words), "level": need["level"]})
		match String(record.get("component_type", "")):
			"asleep":
				var asleep := MineWorldNeeds.asleep_of(obs, me)
				if asleep.is_empty():
					continue
				out.append({"text": _asleep_text(asleep), "level": -1})
			"agenda":
				var next := MineWorldNeeds.next_part(obs)
				if next.is_empty():
					continue
				var key := "ui.row.agenda-next.punctual" if next["punctual"] else "ui.row.agenda-next"
				out.append({"text": MineWorldText.text(key, {"label": next["label"],
					"place": place_of.call(obs, next["place"]),
					"from": MineWorldClockFormat.clock(next["from"])}), "level": -1})
	return out


## The rows' text only: `entries` without the levels.
static func rows(obs: MineWorldObservation, place_of: Callable) -> PackedStringArray:
	var out := PackedStringArray()
	for entry in entries(obs, place_of):
		out.append(entry["text"])
	return out


## A place as this observation alone words it: its name, else its tags, else its id.
static func place_here(obs: MineWorldObservation, id: String) -> String:
	var known := MineWorldPlaceNames.new().words(obs, id)
	return known if known != "" else id


## A place as the player reads it: with the names and tags the link remembers.
func _place(obs: MineWorldObservation, id: String) -> String:
	var known := _link.place_words(id) if _link != null else ""
	return known if known != "" else place_here(obs, id)


static func _asleep_text(asleep: Dictionary) -> String:
	var since := MineWorldClockFormat.clock(asleep["since"])
	if asleep["alarm"] == null:
		return MineWorldText.text("ui.row.asleep.no-alarm", {"since": since})
	return MineWorldText.text("ui.row.asleep", {"since": since, "alarm": MineWorldClockFormat.clock(asleep["alarm"])})


func _render(obs: MineWorldObservation) -> void:
	if _hud == null:
		return
	var rows := entries(obs, _place)
	while _lines.size() < rows.size():
		_lines.append(_hud.add_line(""))
	for i in _lines.size():
		_lines[i].visible = i < rows.size()
		if i < rows.size():
			_lines[i].text = rows[i]["text"]
			_show_bar(i, rows[i]["level"], rows[i].get("maximum", MineWorldNeeds.LEVEL_MAX), _lines[i])
		elif _bars.has(i):
			(_bars[i] as ProgressBar).visible = false
	_show_asleep(obs)


## While I sleep: the view dims, and the way to wake up is a line of its own, or, where the world takes no step from
## me, why it does not. Wake-up is a menu offer once the
## B self menu (PR #250) is in; until then the line says that moving wakes me (F-Ne-7; the server's `acted`).
func _show_asleep(obs: MineWorldObservation) -> void:
	var asleep := not MineWorldNeeds.asleep_of(obs, obs.observer()).is_empty()
	if _advance != null:
		_advance.tell_asleep(asleep)
	if _env != null:
		_env.adjustment_brightness = ASLEEP_BRIGHTNESS if asleep else 1.0
	if asleep and _wake_hint == null:
		_wake_hint = _hud.add_line("")
	if _wake_hint != null:
		_wake_hint.visible = asleep
		if asleep:
			var advancing := _advance != null and _advance.is_running()
			var kept: Variant = obs.unavailable_reason(SliceLink.MOVE_ACTION)
			var said := MineWorldText.text("hud.asleep.move-to-wake") if kept == null \
				else MineWorldText.text("ui.walk-kept", {"reason": SliceLink._shown_reason(kept)})
			_wake_hint.text = MineWorldText.text("ui.night.hint") if advancing \
				else "%s   ·   %s" % [said, MineWorldText.text("ui.night.skip_hint")]


## A bar beside a need's row: the disclosed level on the pack's own scale (`MineWorldNeeds.LEVEL_MAX`), or a
## reserve's owner bar on the maximum the owner disclosed.
func _show_bar(index: int, level: int, maximum: int, line: Label) -> void:
	if level < 0:
		if _bars.has(index):
			(_bars[index] as ProgressBar).visible = false
		return
	if not _bars.has(index):
		var bar := ProgressBar.new()
		bar.min_value = 0
		bar.max_value = MineWorldNeeds.LEVEL_MAX
		bar.step = 200
		bar.show_percentage = false
		bar.custom_minimum_size = BAR_SIZE
		bar.add_to_group(SliceHudPanel.STATUS)
		# The line's own, so that it goes where the line goes when one above it takes more room.
		line.add_child(bar)
		_bars[index] = bar
	var shown := _bars[index] as ProgressBar
	# Beside the row's text, never over it: a reserve row ("… 1849 / 2000 kcal …") is wider than a word row.
	# Measured with the font and size the label draws with, for the text it holds now (a label's minimum
	# size lags a text change until the next layout pass, and differs per locale).
	var font := line.get_theme_font("font")
	var size := line.get_theme_font_size("font_size")
	var width := font.get_string_size(line.text, HORIZONTAL_ALIGNMENT_LEFT, -1, size).x
	shown.position = Vector2(maxf(BAR_X - line.position.x, width + BAR_GAP), BAR_Y_OFFSET)
	shown.max_value = maximum
	shown.value = level
	shown.visible = true


func _notice(late: Dictionary) -> String:
	var employer := _link.shown_text(late["employer"]) if _link != null else String(late["employer"])
	var level := MineWorldText.code("word", late["level"])
	if late["absent"]:
		return MineWorldText.text("ui.notice.missed-shift", {"employer": employer, "level": level,
			"count": late["count"]})
	return MineWorldText.text("ui.notice.late-for-shift", {"employer": employer,
		"minutes": MineWorldClockFormat.whole_minutes(late["late_by"]), "level": level, "count": late["count"]})
