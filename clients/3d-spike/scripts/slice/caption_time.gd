## How long the 3D slice shows a line of conversation (PR CC-d §4.4, `ARC-393`; `PRESENTATION.md` §11): the
## shared `MineWorldLineTime` rule, with the pack's minimum.
##
## A heard line's `conversation-history` entry carries when it was said (`at`) and when it ends (`until`); the
## caption stays max(`events.bubble_min_seconds`, (until − at) ÷ time_scale) wall seconds, the key the 2D
## client reads from its pack (`clients/2d/PRESENTATION.md` §4.1). A line with no `until` (an entry from before
## CC-d, or the player's own line echoed on its accepted result, whose end the result does not carry) keeps
## the caption's own reading time (`ControlsHud.caption`). Presentation only: nothing is decided from it.
class_name SliceCaptionTime
extends RefCounted

## The pack file the minimum is read from, relative to the pack's root (optional; JSON, as the 2D client's
## `renderer/godot.yaml`).
const FILE := "renderer/godot.yaml"

var min_seconds := MineWorldLineTime.DEFAULT_MIN_SECONDS


## The minimum the selected pack names under `events.bubble_min_seconds`, or the default when the pack has no
## such file or key (the greybox pack). A malformed file is reported and the default kept.
static func from_pack(pack: SlicePack) -> SliceCaptionTime:
	var timing := SliceCaptionTime.new()
	if pack == null or not FileAccess.file_exists(pack.path(FILE)):
		return timing
	var parsed: Variant = JSON.parse_string(FileAccess.get_file_as_string(pack.path(FILE)))
	var events: Variant = parsed.get("events") if typeof(parsed) == TYPE_DICTIONARY else null
	var minimum: Variant = events.get("bubble_min_seconds") if typeof(events) == TYPE_DICTIONARY else null
	if typeof(minimum) in [TYPE_INT, TYPE_FLOAT] and float(minimum) > 0.0:
		timing.min_seconds = float(minimum)
	elif typeof(parsed) != TYPE_DICTIONARY:
		push_warning("[mineworld-slice] %s is not a JSON object; the caption minimum stays %s s"
			% [pack.path(FILE), timing.min_seconds])
	return timing


## Wall seconds to show a line said from `at` until `until` at the clock's `time_scale`, or -1 (the caption's
## own reading time) when the line carries no `until`.
func seconds(at: Variant, until: Variant, time_scale: int) -> float:
	return MineWorldLineTime.shown_seconds(at, until, time_scale, min_seconds, -1.0)
