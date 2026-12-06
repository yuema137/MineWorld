class_name SliceQuit
## How the 3D slice quits, in its check and probe modes and on a player's close: only once background pipeline
## compilation has drained, because quitting while any is still queued can hang Godot's exit forever (#609).
##
## The hang (Godot 4.7.2, unchanged on master; godotengine/godot#117064, #125097): at quit,
## `WorkerThreadPool::exit_languages_threads` wakes each worker once and waits for all of them to report idle.
## A worker reports idle only when both its task queue and the low-priority queue are empty. Pipeline
## compilations are low-priority tasks, one at a time on a 4-thread pool; with any still queued, three workers go
## back to sleep, the fourth drains the queue, and nothing wakes the three again. Under lavapipe each compilation
## is slow and the slice queues many (scratch run 46545045737: 148 at quit), so the landmark check hung after
## `all landmark checks pass` until its 60-minute limit (#609).
##
## The drain is a FIFO barrier: a do-nothing low-priority task queued behind every compilation runs only after
## each of them has left the queue. One round is: read the pipeline-compilation counters, queue the barrier,
## wait for it, then wait `STABLE_FRAMES` drawn frames; the queue is empty when the counters did not move in the
## round (nothing new was queued behind the barrier).
##
## Two policies share the drain. A check or probe mode (`when_drained`) is strict: it waits up to `LIMIT_MS` and,
## if the queue has not drained, fails loudly (`FAIL pipeline compilations did not drain`, exit `DRAIN_FAILED`
## for a run that had passed) rather than letting the quit hang silently. A player's close (`when_drained_closing`)
## waits at most `CLOSE_LIMIT_MS`, then quits anyway and logs it: a close always closes.

const STABLE_FRAMES := 10
## Check, probe and tool runs. Measured under lavapipe on a hosted runner (#657's proof run 46555274059, one
## round each): 474 s after the landmark check, 231 s, 55 s, 43 s and 9 s after the far-field checks, 28 s and
## 20 s after the pier's. The longest is 79 % of the first cap of 10 min; 20 min leaves a slower runner room
## before it fails closed for capacity alone, inside the tests' 60-minute slice limit.
const LIMIT_MS := 20 * 60 * 1000
## A player's close. The measured drains: 56-69 ms on Metal with nothing queued (local macOS, 2026-12-01); under
## lavapipe, 9-474 s after a check run (above), so a close there quits at the cap with compilation still queued,
## and logs it. Three seconds covers a weak GPU's tail without making a close feel stuck.
const CLOSE_LIMIT_MS := 3000
const DRAIN_FAILED := 4


## A check or probe mode: quits `tree` with `code` once background pipeline compilation has drained, or fails
## loudly after `LIMIT_MS` (see the class doc). Await it: it returns only into the frame the quit ends, so nothing
## the caller does after it runs.
static func when_drained(tree: SceneTree, code: int) -> void:
	var drained: bool = await _drain(tree, LIMIT_MS)
	if not drained:
		print("FAIL pipeline compilations did not drain in %d s; the quit may hang (#609)" % (LIMIT_MS / 1000))
		code = DRAIN_FAILED if code == 0 else code
	tree.quit(code)
	await tree.process_frame


## A player's close: the same drain, at most `CLOSE_LIMIT_MS`, then the quit whatever the queue holds (logged).
## `overlay` (the caller's "Closing…") is called deferred, as a call of its own: an error in it cannot stop the
## close (#657 review).
static func when_drained_closing(tree: SceneTree, code: int, overlay := Callable()) -> void:
	if overlay.is_valid():
		overlay.call_deferred()
	var drained: bool = await _drain(tree, CLOSE_LIMIT_MS)
	if not drained:
		print("[quit] closing with pipeline compilation still queued after %d ms; quitting anyway (#609)"
			% CLOSE_LIMIT_MS)
	tree.quit(code)
	await tree.process_frame


## A player's second close once the closing has outlasted `CLOSE_LIMIT_MS`: the quit at once, no drain (logged).
static func now(tree: SceneTree, code: int) -> void:
	print("[quit] a second close after the closing cap: quitting at once (#609)")
	tree.quit(code)
	await tree.process_frame


## Whether background pipeline compilation drained within `limit_ms` (true at once without a RenderingDevice:
## headless or Compatibility compiles nothing in the background).
static func _drain(tree: SceneTree, limit_ms: int) -> bool:
	if RenderingServer.get_rendering_device() == null:
		return true
	var began := Time.get_ticks_msec()
	var first := pipeline_compilations()
	var rounds := 0
	while Time.get_ticks_msec() - began <= limit_ms:
		rounds += 1
		var before := pipeline_compilations()
		var barrier := WorkerThreadPool.add_task(func() -> void: pass, false, "SliceQuit drain barrier (#609)")
		while not WorkerThreadPool.is_task_completed(barrier):
			if Time.get_ticks_msec() - began > limit_ms:
				return false
			await tree.process_frame
		WorkerThreadPool.wait_for_task_completion(barrier)
		for i in STABLE_FRAMES:
			await tree.process_frame
		if pipeline_compilations() == before:
			print("[quit] pipeline compilation drained: %d queued since the quit began, %d round(s), %d ms (#609)"
				% [pipeline_compilations() - first, rounds, Time.get_ticks_msec() - began])
			return true
	return false



## Every render pipeline requested so far, of all kinds (Godot's pipeline-compilation monitors). The counters
## rise when a compilation is requested, not when it finishes, so they say what was queued, never what is left.
static func pipeline_compilations() -> int:
	var total := 0
	for kind in [RenderingServer.RENDERING_INFO_PIPELINE_COMPILATIONS_CANVAS,
			RenderingServer.RENDERING_INFO_PIPELINE_COMPILATIONS_MESH,
			RenderingServer.RENDERING_INFO_PIPELINE_COMPILATIONS_SURFACE,
			RenderingServer.RENDERING_INFO_PIPELINE_COMPILATIONS_DRAW,
			RenderingServer.RENDERING_INFO_PIPELINE_COMPILATIONS_SPECIALIZATION]:
		total += RenderingServer.get_rendering_info(kind)
	return total
