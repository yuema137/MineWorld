## ARC-57 — Cognition budgets: cost ceilings on wall time, decided before the recorder and the backend

**Date** 2026-10-09 · **Status** accepted; implemented by S10 PR P5a (`mineworld-cognition`,
`budget.py`, `gateway.py`) · **Approved by** the primary session's ruling QS10-18 (2026-10-08) and the
P5a freeze (QP5-4, 2026-10-09) · **Relates to** `ARC-56`, `ARC-58`, `INV-4`, step-17 `I-13` · **Design**
`.structured-coding/plans/mvp0/step-17-cognition.md` §3.10, §15.6;
`.structured-coding/plans/mvp0/pr-s10-p5-backends.md` D-P5-8, §5.3, AP5-7 · **Placeholder**
`ARC-S10-d`

**Problem.** A model call costs wall time on a GPU, or money on a user's hosted key. S11-B's
`time_scale` lets one wall second be N simulated seconds, so a ceiling keyed on simulated time
(`ARCHITECTURE.md` §9.1 as first written: calls per simulated hour, tokens per simulated day) costs N
times as much per wall hour at scale N. A ceiling must also stop a call *before* it is made, or it bounds
nothing.

**Options considered:**

```text
(a) ceilings on simulated time (the first §9.1 text)   cost grows with time_scale; rejected by QS10-18
(b) ceilings on wall time, checked after the call      a refused call has already been paid for
(c) ceilings on wall time, checked before the call,    chosen
    with the actual usage charged after it
(d) one shared ceiling per process, no per-seat one    one talkative seat starves every other seat
```

**Choice: (c).** Cost ceilings are keyed on **wall** time and read only an injected clock (UTC epoch
seconds); no budget code reads simulated time. The **context** bound stays on simulated time, because
memory is about a life (`I-13`); it belongs to memory and context assembly (P4, P6), not here.

- **Per seat** (`EntityKey`), rolling windows: `calls_per_wall_hour` (default 20, 3 600 s) and
  `tokens_per_wall_day` (default 30 000, 86 400 s) — `ARCHITECTURE.md` §9.1's numbers re-keyed.
- **Per process:** `max_in_flight` (default 2, FIFO) and `call_timeout_s` (default 20).
- **Order** (`ModelGateway.complete`): key-material check → budget pre-check → in-flight slot → timeout
  around (recorder → backend) → charge. A refused call reaches neither the recorder nor the backend.
- **Pre-check** reserves `ceil(utf8_bytes(messages) / 4) + max_output_tokens`, erring toward refusal; the
  **post-charge** uses the backend's reported usage, or the estimate flagged `estimated`. A transport
  failure charges the call and no tokens; a timeout charges the call.
- **Ledgers:** an in-memory one for tests and a SQLite one (standard-library `sqlite3`) at a path the
  operator configures, never inside a world save (`INV-4`), so a restart neither resets nor
  double-counts a window.
- **Outcomes** are typed, never exceptions: `Completed | Refused | Failed`. A controller falls back on
  `Refused` and `Failed` (P6).

**Consequences.** A world's `time_scale` changes nothing about what cognition may spend per hour of the
operator's day. A crash-looping cognition process cannot spend again after each restart. Prices are
never modelled: tokens are reported, never priced (step-17 §3.10.4).

**Revisit** if a provider bills on a unit that tokens do not bound (for example per-request fees with
no token count), or if per-seat ceilings prove too coarse for many seats sharing one GPU.

**Dated note, 2026-10-14 (S10 P6b, C4): two additive interface changes.** `ModelGateway.complete` gains an
optional keyword `timeout_s`; the call's timeout is the smaller of `call_timeout_s` and `timeout_s`, so a
consult deadline cut by the caller is charged like a timeout (one call, no tokens), where cancelling from
outside would skip the charge. `BackendFailure` gains `retry_after_s` (an integer, 0 to 3 600, or absent),
set by both HTTP adapters from a delta-seconds `Retry-After` on any non-2xx response; an HTTP date is
ignored. The gateway still never retries (`ARC-73`). Failures are never recorded, so cassette format and
keys are unchanged. Ruled by QP6-6 (2026-10-14).

**Dated note, 2026-11-27 (playable dialogue and memory, PR-A / C1): the gateway order and the cancellation
charge.** Design `.structured-coding/plans/mvp0/pr-playable-dialogue-memory.md` revision DM-20261127-3 §4
items 4 and 7 (frozen by the operator 2026-11-27). Authority: `docs/reference/cognition-toml.md` defines
`consult_deadline_s` as "wall seconds from a trigger's receipt to the submit"; the code restarted the budget at
the consult and let a call wait for its in-flight slot outside every bound, so it contradicted its
specification (CLAUDE.md §2.1 rule 4: the code was wrong). Two changes to the **Order** above:

- **Order** becomes: key-material check → budget pre-check → *the timeout starts* → in-flight slot → recorder →
  backend → charge. The bound is the smaller of `call_timeout_s` and the caller's `timeout_s` (what is left of the
  consult's absolute deadline) and covers the wait for the slot. A call still queued when the bound ends never
  reaches the recorder or the backend, returns `Failed` with reason `queue_timeout` (a new, retryable transport
  reason that the decision log does not count as a model call), and costs **no** call. The bound is checked
  again once the slot is held, so no backend call begins at or after it.
- **Charge.** A call that reached the backend costs exactly one call, with the reported tokens on success and no
  tokens on a failure, a timeout or a **cancellation** from outside, dated when it reached the backend (not
  when it was pre-checked). The cancellation is charged, then re-raised; `CassetteMiss` still propagates and is
  never an outcome. This replaces the 2026-10-14 note's "cancelling from outside would skip the charge", in line
  with that note's intent (QP6-6: a call cut for a deadline is paid for). Every exit releases the reservation and
  the slot it took. The ledger is never reset on restart, as before.

The controller side of the same correction (one absolute expiry from `Pending` receipt through the submit lock)
is in `mineworld_cognition/controller/deadline.py` and is cross-referenced from `ARC-73`.

---

## ARC-57 note — world-day ceilings beside the wall ceilings (2026-12-06, MA-3a)

Design `.structured-coding/plans/research-use/pr-ma-3-world-day-budgets.md` §3 and C-a1/C-a2 (frozen by the operator
2026-12-06; Q-MA3a-1 to Q-MA3a-4 answered as recommended). Authority for the change: G-11 in
`memory-architecture.md` (a headless or fast-forwarded world starves its model seats when every ceiling is on
wall time).

- **World-day ceilings exist beside the wall ceilings and are off by default.** `BudgetPolicy` gains
  `calls_per_world_day` and `tokens_per_world_day` (`[budgets]` in `cognition.toml`), both unset. Unset, the
  world-day pre-check reads nothing and refuses nothing, so every existing configuration, decision log and
  cassette behaves as before.
- **They read only the world instant the caller passes,** which comes from an Observation or a perceived fact,
  never from a host clock or a time scale. `ModelGateway.complete` gains the keywords `world_at` and
  `world_instance`. The world day is `world_at // 86 400`, the calendar bucket memory already uses, not a rolling
  window, so a run and its replay draw the same boundaries. With a world-day ceiling set and either keyword absent
  the call is `Refused` as `world_time_unknown`: the day is never guessed. The controller passes, for every call of
  one consult, the instant its recall is made at (the later of the newest observation's `at` and the trigger
  fact's `at`) and the welcome's world instance.
- **The wall ceilings still bound what cognition may spend per hour of the operator's day.** This note keeps the
  reason of the record above (cost grows with `time_scale`) intact. A hosted world that sets only world-day
  ceilings at scale N still has its wall ceilings, and the wall pre-check runs first.
- **Order** becomes: key material → wall pre-check → *world-day pre-check* → the timeout starts → in-flight slot
  → recorder → backend → charge. A refused call reaches neither the recorder nor the backend. A charge records the
  world instance and the world day beside its wall instant. The reservation held while a call is in flight counts
  toward its world day as it does toward the wall windows.
- **Ledger.** `SqliteLedger` rows gain `world_instance` and `world_day`, and a world-day window is keyed by
  (world instance, seat, day): seats of different worlds never share one. The wall windows keep their key (the
  seat, across worlds). Pruning by wall age keeps the rows of the newest world day charged for each (world
  instance, seat), since a world day can outlast `KEEP_S` of wall time in a paused or slow world. The file's
  schema is SQLite's `user_version` = 2. A ledger of schema 1 (every ledger written before MA-3a: the table, and
  `user_version` 0) is **recreated, never migrated, and loudly** (Q-MA3a-4 as ruled; red team 691, D-2): on
  opening, it is renamed to `<ledger>.schema1`, never deleted (when that name is taken, the first free
  `<ledger>.schema1.<n>`, n = 2, 3, …, so an earlier upgrade's file is never overwritten and the upgrade is never
  refused); an empty schema-2 ledger is created in its place; and one line on standard error names both files and
  says that the spend history of the current wall windows was reset, once, by the upgrade. A second start finds
  schema 2 and does nothing. This is the one exception to this record's rule that a restart never resets the
  spend: a single, reported reset at the upgrade, which a ledger permits because it holds no world truth (as a
  memory home, QS28-8). Refusing instead would have made every hosted operator delete a file by hand even with
  the world-day ceilings unset. A ledger of any other schema (a newer version's) is refused by name
  (`UnsupportedLedger`, a `ConfigError`) and left untouched.
- **`lm-summarise`.** Its `calls_per_sim_day` stays the policy's own retention parameter, not a cost ceiling. Its
  calls also count toward the seat's world-day ceilings when one is set: the retention host gives each assisted
  pass's gateway the pass's `now` (fixed by the triggering fact) and the home's world instance.
- A refusal is `Refused(BudgetRefusal("calls_per_world_day" | "tokens_per_world_day", spent, asked, ceiling))`. In
  hosted mode it behaves like the wall refusals: the consult ends `budget`, the decision log names the limit, and
  the seat is handed back. Whether a call is refused depends only on world days and earlier charges, so it is
  reproducible from the same request sequence.
- **Notice and counter (with #716).** A world-day refusal is reported like a wall one: the consult counts in
  `budget_refusals`, and the first refusal of a seat and ceiling in a world day prints one stderr line naming the
  ceiling, the spend, the world day and world, and the `[budgets]` key that raises it
  (`budget.world_day_notice`). It is quiet for the rest of that world day however far the wall clock moves, and
  speaks again in the next. `world_time_unknown` prints once per seat and names the two keys to unset.
