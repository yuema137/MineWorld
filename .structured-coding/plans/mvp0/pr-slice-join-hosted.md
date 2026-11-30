# SJ: the 3D client joins a hosted world like the 2D client, and a non-interactive join check

## Status and authority

**DESIGN FROZEN 2026-11-29** — operator approved in the primary session (reply "可以"): Q-SJ-1, Q-SJ-2 and
Q-SJ-3 answered as recommended (`--sit-points` rename with bare `--seat` refused; the join check passes with
`drawn=none`; 3D keeps the default `visitor` seat). Lane brief `_planning/LANE_BRIEF_20261129.md`; implementation
runs in a fresh execution session under the §9 contract.

**Implementation 2026-11-30:** C1–C3 implemented on `feat/slice-join-hosted` (worktree
`/Users/yuema137/mineworld-worktrees/impl-sj`, base `origin/main` `7b092d2a`); local evidence in §7, bounded
discoveries in §7.1. READY FOR OPERATOR REVIEW once red-team review and the PR's CI are recorded; not merged.

Base: `origin/main` `0bd0f0d7` (merge of #616). Branch `docs/pr-design-slice-join-hosted`, worktree
`/Users/yuema137/mineworld-worktrees/slice-join-hosted`.

No frozen design covers this. Step-12 SD-A11 and step-15 F-S14-1 specified the 3D join as
`--server=host:port --invite=TOKEN` (`=` forms only) and that is what exists; nothing specifies parity with
the 2D launcher's space-separated forms, and nothing specifies a world-agnostic, non-interactive join check
(ON-b `pr-01b-brief-harness.md` §9.3 recorded A5c `NOT RUN` for that reason, D-b8).

## 1. Problem and the truth established by a real run

Three statements disagreed:

1. The luna trial: "3D cannot join the trial server; `mineworld-2d --server … --invite …` works for 2D only".
2. ON-b C2: "`mineworld-slice` joins a hosted world only interactively; its headless modes self-host".
3. The review of #574: "the 3D client can already join any running world".

A real local run on `origin/main` `0bd0f0d7` settles it (script and logs in
[`slice-join-hosted-evidence/`](slice-join-hosted-evidence/); invites removed). The server was started as
`trial-luna/trial/start-server.sh` does — `mineworld server worlds/market-town --listen 127.0.0.1:7989 --solo
--town --save <dir>` with `MINEWORLD_INVITE` set — without `--decisions` (an LM controller file, irrelevant to
joining; residents ran on the in-server rule controller).

| Case | Command (invite elided) | Result | Evidence |
| --- | --- | --- | --- |
| E-1 the trial's 2D line, given to the 3D launcher | `./mineworld-slice --server 127.0.0.1:7989 --invite T --world-key=market-town --seat visitor` | **No join.** Bare `--seat` is the launcher's S33-f sit-point check (`mineworld-slice:189` → `--slice-seat`); `--server`, the address, `--invite`, the token and `visitor` fall through `*)` (`:219`) as stray arguments; `SliceLink.address_from_args()` reads only `--server=` (`slice_link.gd:128`). Output: `== S33-f -- every sit point holds …`, `FAIL: no --server= given`, exit 1. The server log shows no connection. | `space-client.log`, `space-server.log` |
| E-2 the `=` forms, windowed (play) | `./mineworld-slice --server=127.0.0.1:7989 --invite=T --world-key=market-town --seat=visitor` | **Joined and played.** `[link] seated as visitor [observer 20 …]`, `in the High Street [place 8]`, figures Carol, Erin, Felix, Grace, Hana, Ivan drawn and perceived, moves accepted and corrected by the server. Stopped by the run's 60 s limit (exit 124). | `equals-client.log` |
| E-3 the `=` forms, headless `--observe` (an existing scripted mode) | the E-2 line plus `--observe --observe-log=F --watch=10` | **Joined headless, then the probe failed.** `seated as visitor`, voices heard; the seat stood in `The Flats (not drawn by this slice) [place 1]`; `FAIL: could not step out onto the street (); in 1`, `OBSERVE FAILED`, exit 1. `--observe` needs the depiction's street bound through the seat's own drawn door (`slice_probe_world.gd:1400–1415`, `SliceLayout.street`); Market Town's 3D depiction does not draw The Flats, so no street is bound. | `observe-client.log` |

Conclusions:

- **C-1.** The 3D client joins a running hosted world, including the trial's `--solo --town` server, through
  the shared protocol client (`clients/3d-spike/mineworld` → the shared `MineWorldClient`). #574's review is
  right for the `=` forms. The launcher's own usage line documents them (`mineworld-slice:89–91`).
- **C-2.** The trial's failure is a launcher **argument-syntax gap**, made worse by a **flag collision**: the
  2D launcher accepts `--server ADDR`, `--invite TOKEN`, `--seat NAME` and their `=` forms
  (`mineworld-2d:78–83`); the 3D launcher accepts only `=` forms, and its bare `--seat` silently starts an
  unrelated windowed check. A player who types the 2D line gets an offline sit-point check, not an error.
- **C-3.** ON-b's statement is half right. The headless modes do **not** self-host unless `--world` is given;
  `--observe` with `--server=` joins an external server headless (that is exactly how
  `tools/cli/tests/agent_with_3d_observer.rs:382–399` uses it). But every existing headless connected mode is
  a world-shaped walk (street, doors, station, route) that fails on a world whose depiction does not match
  (E-3). **There is no world-agnostic, non-interactive join check**, so A5c (a brief's freshly built world)
  has nothing to run.
- **C-4 (separate finding, out of scope).** Market Town's 3D depiction does not draw `The Flats`, where the
  town controller can leave the `visitor` seat before a player takes it (E-3 vs E-2: same world, place 1 vs
  place 8 depending on when the join happened). Reported to the coordinator; not fixed here.

## 2. Scope

### 2.1 In scope

- **(a) Launcher parity.** `mineworld-slice` accepts `--server ADDR`, `--invite TOKEN`, `--seat NAME`,
  `--nickname NAME` exactly as `mineworld-2d` does, in addition to the existing `=` forms, and forwards only the
  `=` forms to Godot (the client's parsers are unchanged). Joining elsewhere without an invite is refused by
  the launcher with the 2D launcher's message (`mineworld-2d:250–252`).
- **(a′) The collision.** The S33-f sit-point check moves from bare `--seat` to `--sit-points` (it forwards
  `--slice-seat` as before; the client side is unchanged). Bare `--seat` with no value is refused with a
  message naming `--sit-points`. One caller changes: `scripts/ci_layer.py:261`. No alias is kept (CLAUDE.md §4
  rule 12: no compatibility debt before a stable public contract; the launcher flags are developer tooling).
- **(b) A non-interactive join check.** `./mineworld-slice --server … --invite … --world-key=K [--seat S]
  --join-check [--join-wait=<s>]` → Godot headless with `--slice-join-check`. World-agnostic: it names no
  place, walks nowhere and submits no `ActionIntent`.

### 2.2 Not in scope

- Any server, protocol, kernel or contract change. The join already works (C-1).
- The 3D default seat (`visitor`, `slice_link.gd:139`) versus the 2D join screen (ARC-345). Parity of the
  no-seat behaviour is a separate UX decision; this PR keeps `visitor` as the 3D default.
- Drawing The Flats (C-4) or any depiction change.
- The packaged launcher (`tools/launch`), which already passes `--server=`/`--invite=`/`--seat=` forms
  (`tools/launch/LAUNCHER.md` §4 step 5).
- Changing ON-b's harness. Once this merges, ON-b (or its follow-up) calls `--join-check` for A5c; that
  edit belongs to the onboarding effort's owner.

### 2.3 Invariants

- **I-1 (no duplicated game logic).** The join, seating, observation and refusal paths are the existing
  `SliceLink` / shared `MineWorldClient` ones. The check reads what the client already knows
  (`client.is_seated()`, `link.here`, the depiction's drawn places, `SliceMain._refuse`); it adds no rule,
  no place name and no protocol code. Nothing is copied from the 2D client; the 2D client is not touched.
- **I-2 (no world perturbation).** The join check submits no intent and disconnects with the shared client's
  `disconnect_from_world`. The seat returns to the server's controller on disconnect exactly as after any
  player leaves.
- **I-3 (truthful exit).** Exit codes follow the existing harness: 0 PASS, 1 FAIL, 3 a refusal by name
  (`SliceMain._refuse`, `slice_main.gd:208`). A failed check never exits 0.
- **I-4 (no secrets in output).** The invite is never printed by the launcher or the check (step-12 SD-A11).
- **I-5 (existing modes unchanged).** Every existing `=`-form invocation, `--world` hosting path and scripted
  mode behaves as before, except bare `--seat` (a′).

## 3. Design

### 3.1 Launcher argument normalisation (`mineworld-slice`)

The launcher's single `for a in "$@"` loop (`:177–223`, plus the second pass at `:229–231`) cannot consume a following value. It becomes a
`while [ $# -gt 0 ]` loop with `shift`, the same shape as `mineworld-2d:76–100`. New cases:

```text
--server)    need a value; args+=("--server=$2"); server_given=1; shift
--invite)    need a value; args+=("--invite=$2"); invite_given=1; shift
--seat)      need a value not starting with "--", else refuse (a′); seat_given=1; args+=("--seat=$2"); shift
--nickname)  need a value; args+=("--nickname=$2"); shift
--sit-points) args+=("--slice-seat"); scripted=1        (was: --seat)
--server=*)  server_given=1; args+=("$a")               (now recorded)
--invite=*)  invite_given=1; args+=("$a")               (now recorded)
--join-check) args+=("--slice-join-check"); scripted=1; headless=1
--join-wait=*) args+=("$a")
```

After the loop: if `server_given=1`, `world=0` and `invite_given=0`, exit 2 with
`error: joining <addr> needs the invite its server printed: --invite TOKEN`. If `--join-check` is given
without `--server` and without `--world`, exit 2 (`--join-check needs --server or --world`). `--world` with
`--join-check` is allowed (it hosts locally, then checks) and is how the deterministic validation runs.

A value that is missing (end of arguments) is refused with exit 2 and the flag named; the launcher never
guesses.

### 3.2 The join check (`--slice-join-check`)

New file `clients/3d-spike/scripts/slice/slice_probe_join.gd` (estimated < 120 lines), not added to
`slice_probe_world.gd` (1 792 lines, already past the §4 800-line warning). It registers `join-check` as a
connected mode the same way `SliceProbeWorld` registers its modes (`WORLD_MODES`, `_run`); the exact hook
(a mode in `WORLD_MODES` dispatching to a function in the new file, or a sibling harness class) is decided at
implementation after reading `slice_probe.gd:129–175` and `slice_main.gd`'s probe wiring, and recorded.

Behaviour:

1. If `slice.link == null` (no `--server=`): print `FAIL: no --server= given`, exit 1.
2. Wait up to `--join-wait` seconds (default 30) on physics-independent wall time for: seated
   (`link.client.is_seated()`), a current place (`link.here != ""`), and reconciliation done
   (`not link._reconcile`, the same condition `_observe_from_street` waits on — read through a public accessor
   added to `SliceLink` if the field is private by convention).
3. A refusal by name during the wait (`FAR_FIELD_MISSING`, `FAR_FIELD_WORLD_UNKNOWN`,
   `PRESENTATION_WORLD_MISSING`, `PRESENTATION_PACK_INVALID`, a join refusal from the server such as a bad
   invite or a held seat) already exits 3 through `SliceMain._refuse` or the link's refusal path; the check
   adds nothing there except making sure a server-side join refusal reaches the same exit 3 path (verify; if
   it does not, route it, recorded as a bounded discovery).
4. On success print one machine-readable line and a human line, then disconnect:

   ```text
   JOIN-CHECK {"seat":"visitor","observer":20,"place":"8","drawn":"room|street|shell|none","figures":6}
   join check: PASS  seated as visitor in place 8, drawn as room, 6 figures perceived
   ```

   `drawn` is the client's own binding of the seat's place (`link.layout.drawn_as`, `SliceLayout`), `none`
   when the depiction does not draw it (C-4's case). `place` is the entity id the server disclosed, never a
   name the client invented.
5. Verdict: **PASS** iff seated with a current place within the wait and no refusal. `drawn=none` is reported,
   not failed — whether an undrawn seat place fails a gate is the gate's decision (§8 Q-SJ-2). Timeout →
   `FAIL: not seated after <n> s`, exit 1.

### 3.3 Use in A5c (for the onboarding owner, informative)

```text
./mineworld-slice --server ADDR --invite TOKEN --world-key=<id> --seat <seat> --join-check
  exit 0  → A5c PASS (with the JOIN-CHECK line recorded)
  exit 3  → A5c NOT YET DRAWN (the refusal line recorded), as ON-b's B-4 rule already states
  exit 1  → A5c FAIL
```

## 4. Commit plan

### C1 — launcher parity and the `--seat` collision

1. **Goal.** The trial's 2D line works unchanged with `mineworld-slice` (E-1 becomes E-2).
2. **Scope.** `mineworld-slice` (loop, cases, refusals, usage header lines 70, 89–91); `scripts/ci_layer.py:261`
   (`--seat` → `--sit-points`); `clients/3d-spike/README.md` join line if it shows a form. Unchanged: every
   `--slice-*` flag the client reads; `--world` hosting.
3. **Implementation.**
   - [x] `while/shift` loop preserving every existing case and its side effects (`continue` cases keep not
         forwarding).
   - [x] space forms for `--server`, `--invite`, `--seat`, `--nickname`; `--sit-points`; refusals (missing
         value, bare `--seat`, server without invite).
   - [x] usage header and the rejoin hint (`:511`) show both forms.
   - [x] `ci_layer.py` caller.
4. **Validation.** Launcher-level, no Godot needed for the refusal cases (`GODOT=/usr/bin/true` makes the
   launcher's PATH check pass and the Godot call a no-op; the argument vector is checked by a small
   `GODOT=<script that prints its argv>` stub kept under the evidence directory, not in the product):
   - [x] E-1's exact line forwards `--server=127.0.0.1:7989 --invite=<T> --world-key=market-town --seat=visitor`
         and no stray argument.
   - [x] `=` forms forward byte-identical vectors to `origin/main` for: play, `--world`, `--world --link`,
         `--world=lakeside --sit-points` (vs old `--seat`), `--observe`, `--perf` (default parity).
   - [x] negative: `--server X` without invite → exit 2 and the message; `--seat` last → exit 2; `--seat
         --link` → exit 2 naming `--sit-points`; `--invite` last → exit 2.
   - [x] real run: E-1's line against the §1 server joins (`seated as visitor` in the client log).
5. **Acceptance.** All of 4 recorded with outputs; `shellcheck` clean if installed (else NOT RUN, stated).
6. **Failure cases.** Missing values and the collision stop with exit 2 and a message; nothing falls back.
7. **Commands/evidence.** recorded in §7.
8. **Boundary.** Launcher and its one caller only.

### C2 — `--join-check`

1. **Goal.** A world-agnostic, non-interactive 3D join check with truthful exit codes (A5c's runner).
2. **Scope.** `slice_probe_join.gd` (+ `.uid`); the mode registration point (§3.2); `mineworld-slice`
   (`--join-check`, `--join-wait=`); possibly a public accessor on `SliceLink`; the launcher usage header;
   `clients/3d-spike/README.md` one line under scripted checks.
3. **Implementation.**
   - [x] the check per §3.2; JSON line built with `JSON.stringify`.
   - [x] registration in the existing probe dispatch; no change to other modes.
   - [x] launcher flags.
4. **Validation (Godot via `with-slot.sh`, local).**
   - [x] positive, three worlds on the server path, hosted externally as in §1: Market Town (`--solo --town`,
         the trial shape), Social Café, Lakeside (packs as `mineworld-slice:355–357`) → exit 0, `JOIN-CHECK`
         line, `drawn` recorded per world.
   - [x] positive, `--world --join-check` (self-hosted) → exit 0.
   - [x] negative: wrong invite → non-zero (exit 3 if it routes through the refusal path, else 1), no token in
         output; a closed port → `FAIL: not seated after <n> s`, exit 1 (with `--join-wait=5`); a world key with
         no far field (an ON-b-style fresh world, or a temp copy of a world with `far_field/` removed) →
         exit 3, `FAR_FIELD_…`; a held seat (a second check on the same seat while the first holds it) →
         non-zero with the server's refusal code.
   - [x] no perturbation: the server's facts for the checked seat between join and leave contain no
         client-submitted intent (`mineworld inspect` / transcript of the run's save shows no
         move/act from that connection).
5. **Acceptance.** The listed exits observed with logs; the existing `--world --link` still prints
   `all link checks pass` (regression for the shared dispatch).
6. **Failure cases.** Timeout → FAIL 1; refusal → 3; no `--server=` → FAIL 1. No retries inside the check.
7. **Commands/evidence.** §7.
8. **Boundary.** One new probe file, its registration, launcher flags, docs lines.

### C3 — CI wiring (small)

- [x] `scripts/ci_layer.py` clients layer: one `--world=market-town --join-check` entry (self-hosted, so CI
      needs no external server), parsed by `ci_godot.py`'s existing exit-code verdict. Relevant-per-PR
      selection (`ci_changes.py` `CLIENT_FILES`) already covers `mineworld-slice`.
- [x] Validation: `python3 scripts/ci_godot.py slice --world=market-town --join-check` locally via
      `with-slot.sh` → PASS.

## 5. Tests and gates

- Deterministic: the launcher argv checks (C1) and the Godot checks (C2/C3). No LM, no paid call.
- Real lifecycle: the §1 server shape (hosted, `--solo --town`, saved) joined by the real 3D client, windowed
  once (play) and headless (check).
- Real-LLM gate: N/A (no LM semantics).
- Full workspace suites: NOT RUN locally (R-LOAD-1); CI's relevant clients layer on the exact head.

## 6. Review questions for the red team

**Ruled 2026-11-29 (operator, primary session):** every question below is answered as recommended.

- Does any existing caller rely on bare `--seat` other than `ci_layer.py:261`? (`git grep` at freeze found only
  that and the usage header.)
- Is the check truly world-agnostic (no place key, no depiction-shaped walk)?
- Does the `while/shift` rewrite change any existing mode's argument vector? (C1's parity table answers it.)

## 7. Evidence ledger

| Item | Result | Where |
| --- | --- | --- |
| §1 E-1 / E-2 / E-3 on `0bd0f0d7` | recorded above | `slice-join-hosted-evidence/` |
| C1 argv: E-1's exact line → `--server=127.0.0.1:7989 --invite=T --world-key=market-town --seat=visitor`, nothing stray; `--nickname Ann` → `--nickname=Ann` | PASS | `argv-parity.log` (stub `argv-stub.sh`, script `argv-parity.sh`) |
| C1 argv parity with `origin/main` (`=` forms): play, `=`-form join, `--nickname=`, `--observe` (external), `--perf`, `--world=lakeside --shots`, `--farfield`, `--market --frames`, `--world`, `--world --link`, `--world=lakeside --sit-points` vs old `--seat`, `--world=market-town --observe`, `--world --street` | PASS (13/13 identical after normalising port, invite, perf timestamp) | `argv-parity.log` |
| C1 refusals: `--server X` without invite (both forms) → exit 2 + the 2D message; `--seat` last → exit 2; `--world=lakeside --seat --link` → exit 2 naming `--sit-points`; `--invite` last, `--server --invite T`, `--nickname` last → exit 2 | PASS | `argv-parity.log` |
| C1 real run: the trial's 2D line given to `./mineworld-slice`, windowed, against the §1 server shape (`--solo --town --save`, invite env) | PASS: `seated as visitor`, `in the High Street [place 8]`, 7 figures; stopped at the 60 s limit (exit 124, as E-2) | `sj-window-client.log`, `run-sj.sh window` |
| C1 `shellcheck` | NOT RUN (not installed on this host) | — |
| C2 positive, hosted externally (§1 shape): Market Town | PASS exit 0, `JOIN-CHECK {"drawn":"street","figures":5,"observer":"20","place":"8","seat":"visitor"}`, then `closing left` | `sj-market-client.log` |
| C2 positive: Social Café | PASS exit 0, `drawn":"room"`, place 2, 3 figures | `sj-cafe-client.log` |
| C2 positive: Lakeside (packs as the launcher hosts it), `--seat alba` | PASS exit 0, `drawn":"room"`, place 3, 5 figures | `sj-lakeside-client.log` |
| C2 Lakeside with the default seat (no `visitor` seat there, Q-SJ-3) | exit 3, `[mineworld-slice] JOIN_REFUSED: unknown_seat: …` | `sj-lakeside-visitor-client.log` |
| C2 positive, self-hosted `--world=market-town --join-check` (also C3) | PASS exit 0, place 2 drawn as room | `sj-ci-join-check.log` |
| C2 negative: wrong invite | exit 3, `JOIN_REFUSED: unauthorized`; invite lines in output 0 | `sj-bad-invite-client.log` |
| C2 negative: closed port, `--join-wait=5` | exit 1, `FAIL: not seated after 0 s (not seated; the connection ended)` (the socket failure ends the wait early) | `sj-closed-port-client.log` |
| C2 negative: world key with no far field (`--world-key=no-such-world`) | exit 3, `FAR_FIELD_MISSING` before the join | `sj-unknown-key-client.log` |
| C2 negative: held seat (windowed player holds `visitor`, a check asks for it) | exit 3, `JOIN_REFUSED: seat_occupied` | `sj-held-client.log`, `sj-held-holder.log` |
| C2 no perturbation: the Market Town save after the check | PASS: the journal holds no `move` request (only the town controllers' `walk-step`, `walk-to`, `eat`, `drink`, `give`); every fact caused | `sj-market-inspect.txt` |
| I-4 no secrets: invite lines in each client's output before cleaning | 0 in every run | `run-sj.sh` (`client.log.invite`) |
| C2 regression: `ci_godot.py slice --world --link` | PASS (`all link checks pass`, exit 0, 116 s) | local run, log not kept |
| C3 `ci_godot.py slice --world=market-town --join-check` via `with-slot.sh` | PASS (`probe probe: PASS (exit 0, 16 s)`) | `sj-ci-join-check.log` |
| C3 `ci_layer.py --list clients-probes`, `--self-test`; `scripts/test_ci_execution.py` | PASS (both new entries listed; self-test passed; 6 passed) | local |
| Godot `SCRIPT ERROR` / parse errors in every kept log | none (only the existing headless `Not supported by this display server`) | `sj-*.log` |
| Remote CI | NOT RUN at the time of writing (the PR's relevant clients layer runs on the exact head) | — |

Godot runs used: 12 of the 20 budgeted (plus two `--import` passes of the fresh worktree).

### 7.2 The CI negative and its mutation check (D-SJ-9, 2026-11-30)

| Item | Result | Where |
| --- | --- | --- |
| `scripts/ci_join_refusal.py` via `with-slot.sh`, self-hosted Market Town, wrong invite | PASS: exit 3, `[mineworld-slice] JOIN_REFUSED: unauthorized: …`, no invite in the output | `sj-ci-join-refusal.log` |
| Mutation, planted locally and not committed: `_join_refusal()` always returns `""` | The new case FAILS as intended: the client exits 1 (`FAIL: not seated after 0 s (not seated; the connection ended)`), and the script reports `exit 1, expected 3` and `no line beginning '[mineworld-slice] JOIN_REFUSED: unauthorized'`. The mutation was then reverted and the tree is clean apart from this change. | local run, log not kept |
| `ci_layer.py --list clients-probes` | lists the new entry | local |

### 7.1 Bounded discoveries and decisions at implementation (no frozen invariant changed)

- **D-SJ-1 (server join refusal → exit 3).** A server-side join refusal (`refused` with no token, then
  `closing`) only reached the link's status line; nothing exited 3. The check now routes it through
  `SliceMain._refuse` as `[mineworld-slice] JOIN_REFUSED: <server code>: the server refused the join as
  <seat>`, the same printed/shown/exit-3 path as every refusal by name (§3.2 step 3).
- **D-SJ-2 (leave, not drop).** The check gives the seat back with the shared client's `leave_world()`
  rather than `disconnect_from_world()`: since S11-B a dropped socket's seat is held for a resume, which would
  keep the seat from its controller and contradict I-2's "exactly as after any player leaves". Logs show
  `closing left`.
- **D-SJ-3 (summary line).** `ci_godot.py`'s verdict needs exactly one `all <mode> checks pass` line and
  never decides on the exit status alone, so the check also prints `all join checks pass` after its
  `JOIN-CHECK` and human lines.
- **D-SJ-4 (no new accessor).** The wait uses the existing `SliceLink.has_first_view()` (seated, a
  latest observation, a current place, reconciliation done); `slice_link.gd` is unchanged.
- **D-SJ-5 (registration).** A sibling harness, `SliceProbeJoin extends SliceProbeWorld` with
  `JOIN_MODES := ["join-check"]`, registered in `SliceMain._start_probe`, `_scripted` and `harness_flags`
  exactly as `SliceProbeSeat`; `slice_probe_world.gd` is unchanged.
- **D-SJ-6 (far-field negative).** The "no far field" case uses a world key nothing presents
  (`no-such-world`) instead of a temporary world copy: the refusal is the same `FAR_FIELD_MISSING` path.
- **D-SJ-7 (trial-luna text).** `trial-luna/trial/` (untracked, the operator's trial folder) has no
  README or guide; `play.sh` launches the 2D client only and shows no 3D command, so nothing there changed.
  The repository's other 3D join lines (`docs/HUMAN_REVIEW_QUEUE.md`, `docs/onboarding/ONBOARDING.md`) use
  `=` forms, which still work.
- **D-SJ-9 (red-team MEDIUM, 2026-11-30, `_reviews/630-20261130.md`).** The only CI entry was the happy path,
  so a regression in refusal handling went unseen. Added `scripts/ci_join_refusal.py` to `clients-probes`.
  It self-hosts Market Town on an OS-chosen port, reads the server's own invite from its join line, and joins
  with a different invite through `./mineworld-slice --server … --invite … --join-check`. PASS requires exit 3,
  a line starting `[mineworld-slice] JOIN_REFUSED: unauthorized`, and neither invite in the client's output.
  The review also flagged the probe's `_exit_code = 3` as redundant beside `_refuse`'s own `quit(3)`. It is
  kept, with a comment, so the probe's final quit cannot overwrite the 3. Evidence is in §7.2.
- **D-SJ-10 (known debt, red-team LOW).** The invite is passed to Godot as a command-line argument
  (`--invite=TOKEN`), so another local user can see it in `ps` while the client runs. The 2D client has the
  same exposure, and it is not output, so I-4 holds. Proposed follow-up, not in this PR: the shared
  client reads the invite from an environment variable (for example `MINEWORLD_INVITE`, which the 2D launcher
  already honours) or from stdin, and both launchers stop forwarding it as an argument. That touches the
  shared protocol module and both launchers, so it belongs in its own PR.
- **D-SJ-8 (C-4 observed again).** Self-hosted (no `--town`) Market Town seats `visitor` in place 2 (drawn as
  room); the hosted `--town` run found it in place 8 (street). Neither run hit The Flats this time; C-4 stays
  out of scope.

## 8. Operator questions

- **Q-SJ-1 (flag rename).** Move the sit-point check to `--sit-points` and refuse bare `--seat` (recommended),
  or keep bare `--seat` and accept only `--seat=NAME` / `--seat NAME` when NAME does not start with `--`
  (ambiguous; a typo silently starts a check)?
- **Q-SJ-2 (undrawn seat place).** The join check reports `drawn=none` and still PASSES (recommended: the check
  proves joining; drawing is A5's far-field/depiction concern), or fails it?
- **Q-SJ-3 (3D default seat).** Keep 3D's default `visitor` for now (recommended; parity with ARC-345's join
  screen is a separate UX PR), or include the join screen here?

## 9. Execution contract (to be filled at freeze)

- Owner: one fresh implementation session in its own worktree; base: `origin/main` at freeze.
- Paths: `mineworld-slice`, `clients/3d-spike/scripts/slice/slice_probe_join.gd(.uid)`, the registration point,
  optionally `slice_link.gd` (one accessor), `scripts/ci_layer.py`, `clients/3d-spike/README.md`, this ledger.
- Heavy jobs through `cast-slots/with-slot.sh`; Godot validation budget ≤ 20 runs, each ≤ 180 s.
- No paid APIs. Push the feature branch and open the PR; never merge, tag or force-push.
