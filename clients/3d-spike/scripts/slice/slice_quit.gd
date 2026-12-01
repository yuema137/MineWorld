class_name SliceQuit
## How every check and probe mode of the 3D slice ends: it quits only once background pipeline compilation has
## drained, because quitting while any is still queued can hang Godot's exit forever (#609).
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
## round (nothing new was queued behind the barrier). A drain that does not finish within `LIMIT_MS` fails loudly
## (`FAIL pipeline compilations did not drain`, exit `DRAIN_FAILED` for a run that had passed) rather than letting
## the quit hang silently.

const STABLE_FRAMES := 10
const LIMIT_MS := 10 * 60 * 1000
const DRAIN_FAILED := 4


## Quits `tree` with `code` once background pipeline compilation has drained (see the class doc). Await it: it
## returns only into the frame the quit ends, so nothing the caller does after it runs.
static func when_drained(tree: SceneTree, code: int) -> void:
	if RenderingServer.get_rendering_device() == null:
		tree.quit(code)  # No RenderingDevice (headless, Compatibility): no pipeline compilation to drain.
		await tree.process_frame
		return
	var began := Time.get_ticks_msec()
	var rounds := 0
	var first := pipeline_compilations()
	while true:
		rounds += 1
		var before := pipeline_compilations()
		var barrier := WorkerThreadPool.add_task(func() -> void: pass, false, "SliceQuit drain barrier (#609)")
		while not WorkerThreadPool.is_task_completed(barrier):
			if Time.get_ticks_msec() - began > LIMIT_MS:
				_failed(tree, code, rounds, first, began)
				await tree.process_frame
				return
			await tree.process_frame
		WorkerThreadPool.wait_for_task_completion(barrier)
		for i in STABLE_FRAMES:
			await tree.process_frame
		if pipeline_compilations() == before:
			break
		if Time.get_ticks_msec() - began > LIMIT_MS:
			_failed(tree, code, rounds, first, began)
			await tree.process_frame
			return
	print("[quit] pipeline compilation drained: %d queued since the quit began, %d round(s), %d ms (#609)"
		% [pipeline_compilations() - first, rounds, Time.get_ticks_msec() - began])
	tree.quit(code)
	await tree.process_frame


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


static func _failed(tree: SceneTree, code: int, rounds: int, first: int, began: int) -> void:
	print("FAIL pipeline compilations did not drain in %d s (%d round(s), %d queued since the quit began); the quit may hang (#609)"
		% [(Time.get_ticks_msec() - began) / 1000, rounds, pipeline_compilations() - first])
	tree.quit(DRAIN_FAILED if code == 0 else code)
