## What a place is called, once for both reference clients (#1082): the names the world disclosed about places, kept
## because a place out of view is still spoken of ("Next: work at …"). Nothing is made up here. An observation is the
## protocol client's `MineWorldObservation`, which this folder does not know by name.
class_name MineWorldPlaceNames
extends RefCounted

## place id -> its `display-name` payload, `{name, forms}`, as last disclosed.
var _names := {}
## The observation last learned from; it picks a name's form for a language.
var _latest: Object = null


## Another world: its places are other places.
func reset() -> void:
	_names.clear()


## Remembers the names `observation` discloses: of places in it, and over the doorways of the place in view (`ARC-363`).
func learn(observation: Object) -> void:
	_latest = observation
	for id in observation.ids():
		if observation.entity(id).get("entity_type", "") == "place" and observation.display_name(id) != "":
			_names[id] = observation.component(id, "display-name")
	_names.merge(observation.door_names(), true)


## The name of place `id` in the selected language, disclosed now or before; else its tags as `observation` (or
## null) lists them now, else `seen_tags`, as they were last seen; else "": the world told nothing to say.
func words(observation: Object, id: String, seen_tags: Array = []) -> String:
	if observation != null and observation.display_name(id) != "":
		return observation.shown_name(id, MineWorldText.language())
	if _names.has(id):
		return _latest.form_for(_names[id], MineWorldText.language())
	var tags: Variant = observation.entity(id).get("tags", []) if observation != null else []
	if typeof(tags) != TYPE_ARRAY or (tags as Array).is_empty():
		tags = seen_tags
	return ", ".join(PackedStringArray(tags))
