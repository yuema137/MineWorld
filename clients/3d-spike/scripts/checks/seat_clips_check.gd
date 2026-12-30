extends SceneTree

## The recorded sitting clips are played from the seat states only (#784): the people check needs no disclosure for them
## (`SliceActivities.unconditioned`) because the world alone seats a person.
##
##   godot --headless --path clients/3d-spike --script res://scripts/checks/seat_clips_check.gd
##
## Bodies: the reference body, the town's body and the first cast look of the default pack whose files are here (`SKIP`
## without any). Then the reference body's machine is broken in each way the rule names, and the rule must say so every
## time.

var _fails := 0


func _init() -> void:
	_run.call_deferred()


func _run() -> void:
	var bodies := {"reference": {"kind": "reference"}, "town": {"kind": "town"}}
	var cast := SliceCast.load_pack(SlicePack.select().dir)
	var looks: Array = cast.looks.keys() if cast != null else []
	looks.sort()
	for look: String in looks:
		var spec := cast.body_for(cast.character_for(look, "7"))
		if String(spec.get("kind", "")) == "cast":
			bodies["cast %s" % look] = spec
			break
	if bodies.size() == 2:
		print("SKIP cast: no buildable cast body in this checkout")
	for label: String in bodies:
		var found := SliceActivities.loose_seat_clips(_machine(bodies[label]))
		print("%s: %d faults" % [label, found.size()])
		for why in found:
			_fail("%s: %s" % [label, why])
	var kind: String = Human.SIT_SETS.keys()[0]
	_caught("a sitting clip in a state of its own", func(m: AnimationNodeStateMachine) -> void:
		m.add_node("rest", _clip(kind + "_SitIdle")))
	_caught("a sitting clip in locomotion", func(m: AnimationNodeStateMachine) -> void:
		var move := m.get_node(Human.MOVE_STATE) as AnimationNodeBlendTree
		(move.get_node("Locomotion") as AnimationNodeBlendSpace1D).add_blend_point(_clip(kind + "_SitDown"), 0.5))
	_caught("another clip in a seat state", func(m: AnimationNodeStateMachine) -> void:
		(m.get_node(kind + "_idle") as AnimationNodeAnimation).animation = "Walk")
	_caught("a way into a seat from elsewhere", func(m: AnimationNodeStateMachine) -> void:
		m.add_transition(Human.MOVE_STATE, kind + "_up", AnimationNodeStateMachineTransition.new()))
	_caught("a seat taken without a request", func(m: AnimationNodeStateMachine) -> void:
		for i in m.get_transition_count():
			if m.get_transition_from(i) == Human.MOVE_STATE and m.get_transition_to(i) == kind + "_down":
				m.get_transition(i).advance_mode = AnimationNodeStateMachineTransition.ADVANCE_MODE_AUTO)
	print("seat_clips_check: %s" % ("PASS" if _fails == 0 else "FAIL"))
	await SliceQuit.when_drained(self, 0 if _fails == 0 else 1)


func _fail(why: String) -> void:
	_fails += 1
	print("[FAIL] %s" % why)


func _clip(animation: String) -> AnimationNodeAnimation:
	var n := AnimationNodeAnimation.new()
	n.animation = animation
	return n


## The state machine of a body built as the client builds a person.
func _machine(spec: Dictionary) -> AnimationNodeStateMachine:
	var rng := RandomNumberGenerator.new()
	rng.seed = hash("seat-clips")
	var n := NPC.make_body(rng, NPC.Pose.STAND, 1.72, spec)
	root.add_child(n)
	var machine := n.body._tree.tree_root as AnimationNodeStateMachine
	n.queue_free()
	return machine


## A machine broken by `breaks` must be named.
func _caught(what: String, breaks: Callable) -> void:
	var machine := _machine({"kind": "reference"})
	breaks.call(machine)
	var found := SliceActivities.loose_seat_clips(machine)
	print("%s: %s" % [what, found])
	if found.is_empty():
		_fail("%s was not found" % what)
