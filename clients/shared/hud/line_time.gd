## How long a line of speech stays shown, in wall seconds, for both reference clients (PR CC-d, `ARC-393`;
## `clients/2d/PRESENTATION.md` §4.1): the 2D client's bubble and the 3D client's caption.
##
## A line takes speaking time in world time: conversation states `spoke` at the line's start (`at`) with the
## instant it ends (`until`), and the same span reaches a listener's `conversation-history`. The line is shown
## for that span converted to wall seconds at the hosted clock's scale, and never for less than the pack's
## minimum, so a one-second line at a fast clock can still be read:
##
## ```text
## shown = max(min_seconds, (until − at) ÷ time_scale)      `until` given (a whole number of world seconds)
## shown = fallback_seconds                                 no `until`: a record from before CC-d (old evidence)
## ```
##
## Presentation only. The span is the world's, read as disclosed; dividing by the clock's scale is a unit
## conversion for drawing, never a rule, and nothing here decides what is sent.
class_name MineWorldLineTime
extends RefCounted

## The pack's `events.bubble_min_seconds` when it names none (PR CC-d §4.4).
const DEFAULT_MIN_SECONDS := 2.5


## Wall seconds to show a line said from `at` until `until` (world seconds; `until` null or not a whole
## number when the record carries none) at the clock's `time_scale` (world seconds per wall second). A scale
## below 1 is read as 1: before the first `clock` frame the client knows none.
static func shown_seconds(at: Variant, until: Variant, time_scale: int, min_seconds: float,
		fallback_seconds: float) -> float:
	if not _whole(until) or not _whole(at):
		return fallback_seconds
	var span := float(int(until) - int(at))
	return maxf(min_seconds, span / float(maxi(time_scale, 1)))


## Whether `value` is a whole number as JSON carries one (Godot reads every JSON number as a float).
static func _whole(value: Variant) -> bool:
	return typeof(value) == TYPE_INT or (typeof(value) == TYPE_FLOAT and value == floorf(value))
