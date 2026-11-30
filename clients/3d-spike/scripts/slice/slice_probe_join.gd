## `--slice-join-check` (SJ §3.2, `.structured-coding/plans/mvp0/pr-slice-join-hosted.md`): whether this
## client joins the world it was given, without playing it. World-agnostic: it names no place, walks
## nowhere and submits no `ActionIntent`. It reads only what the link already knows -- the shared client's
## seat and observer, the place the server disclosed, how this client's depiction binds that place
## (`SliceLayout.drawn_as`), the figures it perceives -- and then gives the seat back.
##
##   JOIN-CHECK {"seat":…,"observer":…,"place":…,"drawn":"room|street|shell|none","figures":n}
##   join check: PASS  seated as … in place …, drawn as …, n figures perceived
##   all join checks pass
##
## Exit 0 when seated with a current place within `--join-wait=<s>` (default 30); 3 when anything is
## refused by name -- a missing far field or depiction before the join (`SliceMain._refuse`, as for every
## scripted run), or the server refusing the join (an invite it does not accept, a held seat), routed to
## the same refusal; 1 otherwise. `drawn` is `none` when the depiction does not draw the seat's place: it is
## reported, not failed (Q-SJ-2). The invite is never printed.
class_name SliceProbeJoin
extends SliceProbeWorld

const JOIN_MODES := ["join-check"]
## How long the join may take, seconds of wall time, unless `--join-wait=` says.
const DEFAULT_WAIT := 30.0
## How long the seat is given back for at the end (the server answers `leave` with `closing left`).
const LEAVE_WAIT := 3.0


static func requested() -> bool:
	return requested_of(JOIN_MODES) != ""


func _modes() -> Array:
	return JOIN_MODES


func _run(mode: String) -> void:
	match mode:
		"join-check": await _join_check()
		_: await super(mode)


## `--join-wait=<s>`, or DEFAULT_WAIT; a value that is not a positive number is -1.
static func wait_from_args() -> float:
	for a in OS.get_cmdline_user_args():
		if a.begins_with("--join-wait="):
			var given := a.substr(12)
			return float(given) if given.is_valid_float() and float(given) > 0.0 else -1.0
	return DEFAULT_WAIT


func _join_check() -> void:
	print("== SJ -- the join check ==\n")
	var link := slice.link
	if link == null:
		print("FAIL: no --server= given")
		return
	var wait := wait_from_args()
	if wait < 0.0:
		print("FAIL: --join-wait= takes a positive number of seconds")
		return
	# Wall time: a join waits on the network, not on physics ticks or drawn frames.
	var began := Time.get_ticks_msec()
	var elapsed := 0.0
	while elapsed < wait and not link.has_first_view() and _join_refusal(link) == "" \
			and link.client.state != MineWorldClient.State.CLOSED:
		await get_tree().process_frame
		elapsed = (Time.get_ticks_msec() - began) / 1000.0
	var refusal := _join_refusal(link)
	if refusal != "" and not link.client.is_seated():
		# `_refuse` itself quits 3 in a harness run; the mode's own status says the same, so the probe's
		# final quit cannot overwrite it with another
		_exit_code = 3
		slice._refuse("[mineworld-slice] JOIN_REFUSED: %s: the server refused the join as %s"
			% [refusal, link.client.seat])
		return
	if not link.has_first_view():
		var why := "seated, but no place disclosed" if link.client.is_seated() else "not seated"
		if link.client.state == MineWorldClient.State.CLOSED:
			why += "; the connection ended"
		print("FAIL: not seated after %.0f s (%s)" % [elapsed, why])
		return
	var place := link.here
	var report := {
		"seat": link.client.seat,
		"observer": link.client.observer,
		"place": place,
		"drawn": String(link.layout.drawn_as.get(place, "none")),
		"figures": link.figures.size(),
	}
	print("JOIN-CHECK %s" % JSON.stringify(report))
	print("join check: PASS  seated as %s in place %s, drawn as %s, %d figures perceived"
		% [report["seat"], place, report["drawn"], report["figures"]])
	await _leave(link)
	print("\nall join checks pass")


## The server's refusal of this connection's join, by its code, or "": a `refused` frame with no token
## (a join, not a request this client never submitted) or the reason the server gave for closing.
static func _join_refusal(link: SliceLink) -> String:
	for answer in link.answers:
		if String(answer.get("token", "x")) == "" and String(answer.get("result", "")) == "refused":
			return String(answer.get("code", "refused"))
	return link.client.close_reason


## Gives the seat back with the shared client's `leave` (I-2): the server returns it to its controller
## at once, exactly as when a player leaves -- not held for a resume, as a dropped socket's seat is.
func _leave(link: SliceLink) -> void:
	link.client.leave_world()
	var began := Time.get_ticks_msec()
	while link.client.state != MineWorldClient.State.CLOSED \
			and Time.get_ticks_msec() - began < LEAVE_WAIT * 1000.0:
		await get_tree().process_frame
	if link.client.state != MineWorldClient.State.CLOSED:
		link.client.disconnect_from_world("join check done")
	print("left     %s" % ("the server closed the connection: %s" % link.client.close_reason
		if link.client.close_reason != "" else "the connection closed"))
