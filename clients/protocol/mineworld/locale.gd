## The one locale selection rule (`ARC-129`, `ARC-363`), the GDScript twin of `mineworld_authoring`'s
## `Locale::matching` and `mineworld_sdk.locale.matching`; all three are held to
## `authoring/tests/fixtures/locale-selection.json`.
##
## Preloaded, not a `class_name`, so a check run outside a client project resolves it.
extends RefCounted


## The offered locale a reader wanting `wanted` reads: `wanted` when offered; else the one offered locale
## with the same language, when exactly one has it; else `""` — the caller's default. `zh-Hans` is read as
## `zh_Hans`. English is a locale like any other here; text whose declarations are English (attributes)
## decides that before asking.
static func matching(wanted: String, offered: Array) -> String:
	var locale := wanted.replace("-", "_")
	if locale == "":
		return ""
	if offered.has(locale):
		return locale
	var language := locale.get_slice("_", 0)
	var same: Array = []
	for candidate in offered:
		if String(candidate).get_slice("_", 0) == language:
			same.append(String(candidate))
	return same[0] if same.size() == 1 else ""
