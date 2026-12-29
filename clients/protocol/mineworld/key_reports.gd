class_name MineWorldKeyReports
extends RefCounted

## How often a body moved by its player's keys reports a `move`, for every client (`server/PROTOCOL.md` §6.2, #1050).
##
## Everything follows from two numbers the protocol publishes: the longest stride (2 m; reported 1.9 m apart at most) and
## the request budget (10 a second). A body reports every half metre; faster than 4 m/s, eight times a second; and
## while a key is held never two strides within a tenth of a second. That bounds the speed too: between two reports it
## goes on for the gap and at most one step of the frame, and that travel has to stay a stride.
##
## A cadence, not a rule of the world: the server judges every stride.

## The longest travel between two reports, metres: under the server's 2 m.
const STRIDE_M := 1.9
## The least travel between two reports, metres.
const LEAST_M := 0.5
## Reports a second of a body that covers more than LEAST_M in their time.
const PER_S := 8.0
## The least time between two reports, seconds: one request of the default budget.
const GAP_S := 1.0 / 10.0


## The fastest a body can go and still report every stride, metres per wall second, when a frame takes `step_s`.
static func fastest(step_s: float) -> float:
	return STRIDE_M / (GAP_S + step_s)


## The travel after which a body going `speed` metres per wall second reports: one step short of the longest stride at
## most, because it is a step farther when it is next asked about.
static func travel_m(speed: float, step_s: float) -> float:
	return minf(STRIDE_M - speed * step_s, maxf(LEAST_M, speed / PER_S))
