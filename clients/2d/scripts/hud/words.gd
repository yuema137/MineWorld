extends RefCounted

## The client's wording: every user-visible string is a message key, looked up in the Presentation
## Pack's gettext file through the engine's `TranslationServer` (`docs/DECISIONS.md` `ARC-70`,
## `clients/2d/PRESENTATION.md` §7).
##
## The one script that reads the wording. Keys are built from data — `"action." + type`,
## `"reason." + code` — so no script holds an action type or a reason code to word it. A key the
## wording does not hold is shown as a readable form of its last part, so a client with no pack still
## says something true; a code nobody worded is shown as the code itself.

## The language selected when nothing else is; the language switch is the settings module's (S20).
const DEFAULT_LOCALE := "en"


## Loads the wording — the shared settings module's catalogs, then this pack's `i18n/`, then the user's
## (`clients/shared/SETTINGS.md` §6.2) — and selects `locale`. Returns what went wrong, for a warning;
## nothing here stops the client. Loading and the fallback are `MineWorldText`'s (S20 SET-a).
static func load_pack(pack_dir: String, locale: String = DEFAULT_LOCALE) -> PackedStringArray:
	var problems := MineWorldText.load_layers(pack_dir)
	if not FileAccess.file_exists(pack_dir.path_join("i18n").path_join(DEFAULT_LOCALE + ".po")):
		problems.append("no wording at %s; keys fall back to the shared layer and their readable form" %
			pack_dir.path_join("i18n"))
	MineWorldText.set_language(locale)
	return problems


## The language selected now, as a catalog stem (`en`, `zh_Hans`): the form of a world-authored name a
## reader picks (`ARC-363`).
static func language() -> String:
	return MineWorldText.language()


## Whether the wording holds `key`.
static func has(key: String) -> bool:
	return MineWorldText.has(key)


## The text of `key` with its `{name}` arguments filled in, or the readable fallback.
static func text(key: String, args: Dictionary = {}) -> String:
	return MineWorldText.text(key, args)


## A menu entry or a result for an action of `type`: `action.<type>` (or `action.<type>.done`), or,
## unworded, the type made readable followed by the names it concerns.
static func action(type: String, args: Dictionary, done: bool = false) -> String:
	var key := "action." + MineWorldText.act_code(type, args, done)
	if has(key):
		return text(key, args)
	var parts := PackedStringArray([readable(type)])
	for value in args.values():
		if str(value) != "":
			parts.append(str(value))
	return " ".join(parts)


## The code a rejection carries: a kernel reason as a string; a system's as the contract's
## `{"system": {"code": …}}`; any other dictionary by its first key (§15.12 E-1).
static func code(reason: Variant) -> String:
	if typeof(reason) == TYPE_DICTIONARY and not (reason as Dictionary).is_empty():
		var system: Variant = reason.get("system")
		if typeof(system) == TYPE_DICTIONARY and typeof(system.get("code")) == TYPE_STRING:
			return String(system["code"])
		return str((reason as Dictionary).keys()[0])
	return "" if reason == null else str(reason)


## Why not, in words: `reason.<code>`, or the code made readable.
static func reason(rejection: Variant) -> String:
	var said := code(rejection)
	return MineWorldText.code("reason", said) if said != "" else ""


## The currency the newest observation disclosed (`MineWorldMoney.currency_of`), set by the composition root on
## every frame; `{}` before one arrives or in a world without one.
static var currency := {}


## An amount of minor units in the world's currency, through the shared formatter (S31-e §5.2): no scale is
## assumed here, so a world without a currency shows the bare integer.
static func money(minor: Variant) -> String:
	return MineWorldMoney.format(minor, currency)


## The status line's day and time: `hud.day_time`, the time in the 12- or 24-hour form the settings
## choose (S20 SD-SET-a-7, `MineWorldClockFormat`).
static func day_time(seconds: int) -> String:
	return MineWorldClockFormat.day_time(seconds)


## World seconds as the pack's clock (13b's `format.clock`, a 24-hour schedule time for the panels'
## rows; the clock setting governs the status line, `day_time`).
static func clock(seconds: int) -> String:
	return MineWorldClockFormat.clock(seconds)


## A need's name, or a word a pack discloses for a need or a lateness level: `word.<word>` (S35 N-e,
## F-Ne-2). A word no layer holds reads as itself.
static func word(a_word: String) -> String:
	return MineWorldText.code("word", a_word)


## A key's last part, made readable: `reason.too_far_away` → "too far away".
static func readable(key: String) -> String:
	return MineWorldText.readable(key)
