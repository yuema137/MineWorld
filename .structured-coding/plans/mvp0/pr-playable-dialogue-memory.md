# Playable dialogue and persistent contextual memory — PR design

## DESIGN FROZEN

Design revision: DM-20261127-3 (frozen sections: §0 rulings, §1, §3, §4, §5 goals/scope/acceptance, §6; live
sections: §5 checkboxes and evidence, §7 status column, §9, §10).
Approved by / evidence: operator, 2026-11-27, relayed by the primary coordinator: "同意三个都按推荐冻结"
("agree, freeze all three as recommended"), covering PR #535 (this design), #536 and #537; every question
Q-D1…Q-D5 answered as recommended. Pre-freeze red-team review
`/Users/yuema137/mineworld-worktrees/_reviews/design-dialogue.md` (verdict FREEZE-AFTER-FIXES) applied as bounded
corrections in DM-20261127-3 (§9); none changes an approved answer.
Implementation base: PR-A (C1) — `origin/main` @ `8c971f0f7b469f05d1bf6f21fc933501eb22c404`. PR-B (C2–C5) —
**dependent on the recovered client integration stack**: `recovered/integration-d586754a` @ `e37ce9fd` exists
locally (not yet on `origin`, not merged). PR-B starts only after that stack and PR-A have merged to `main`, and
its base is the exact `main` SHA recorded then (§0 Q-D4).
Execution contract: [`pr-playable-dialogue-memory-contract.md`](pr-playable-dialogue-memory-contract.md)
Lifecycle: FROZEN

Parent requirement: [`operator-playable-mvp-20261123.md`](operator-playable-mvp-20261123.md) §§1–4, check 2: "a
player speaks, receives a relevant response, and later can verify a remembered prior exchange after
leaving/rejoining and after save/restart". This file is the step design and the PR design for both PRs of this
lane (PR-A = C1, PR-B = C2–C5); it is the one authority for the lane (CLAUDE.md §3.2), and each PR keeps its own
ledger section in §10. Owners: planning — primary coordinator; drafting — design lane L3; execution — one fresh
delegated session per PR; independent red-team — the coordinator's assigned reviewer.

## 0. Operator rulings (2026-11-27) and bounded resolutions

| # | Question | Ruling (operator, 2026-11-27: as recommended) |
| --- | --- | --- |
| **Q-D1** | Which Python runtime runs the talking resident? | **R1.** The launcher uses a locally installed Python ≥ 3.12 environment holding the project's locked cognition packages and talks to local Ollama `qwen3.5:4b`. Missing pieces ⇒ the game starts with rule-driven residents and a message. R2 (private Python inside the app) later, as its own prototype PR. R1 is labelled "requires local runtime", never "self-contained". |
| **Q-D2** | Who talks, who plays? | **Market Town.** Alice Moreau (`alice`) on the LM; the operator plays Vera Lindgren (`visitor`); two-window mode is 2D `visitor` + 3D Wes Calloway (`wanderer`); everyone else on rules. |
| **Q-D3** | May the final check use the local model? | **Yes**, one serial local session: ≤ 8 model calls total, ≤ 180 s inference, ≤ 20 s per reply, ≤ 256 output tokens per reply, 5 scripted player turns, each real-process run ≤ 10 min, ≤ 60 min for all real-process runs, one heavy-job slot, $0. All other tests use scripted/recorded answers. |
| **Q-D4** | Which code does the work start from? | **C1 as its own PR on `main` now; C2–C5 on the recovered integration stack.** |
| **Q-D5** | How far may the implementer go? | **Commit, push, open/update the PR, repair CI up to READY FOR OPERATOR REVIEW. Never merge.** |

**Corrected facts under the approved answers (no answer changes).**

- *Q-D4.* When asked, the design said the integration branch did not exist. It now exists locally at
  `e37ce9fd` (six recovered commits on `003d3543`: S34-e `59b442cc`, `301e3c28`, `eacb816d`, `ff4e41e3`,
  startup `bae264be`, launcher `e37ce9fd`). The approved answer still holds; the merge order it implies is
  explicit: **client-stack recovery PR(s) → `main`; PR-A (C1) → `main`; PR-B (C2–C5) branches from the `main` SHA
  that contains both and targets `main`.** PR-B never stacks on an unmerged branch. Launcher seams were re-audited
  on `e37ce9fd` (§2) and are re-checked on PR-B's actual base before C2.
- *Q-D1 provisioning, in plain words.* "Installed" means: in a MineWorld source checkout on this Mac, run
  `uv sync --locked`, then the cognition command that writes a runtime manifest (§3.4.2); put that environment's
  interpreter path and the manifest path in your cognition profile (§3.3). If the checkout is later updated
  (`git pull`, `uv sync`), the manifest no longer matches and the app falls back to rule-only with a message until
  you regenerate the manifest. System Python alone is not enough.
- *Q-D3 consequences, in plain words.* The local 4B model may still fail to use the correction (it ignored prior
  lines once before: F-P7-5, recorded in `pr-p6c-fgd-memory-coherence.md` §1). PR-B may therefore reach READY FOR
  OPERATOR REVIEW with the live gate recorded as FAIL or INCONCLUSIVE. In that case the PR body and the progress
  page say **"check 2 NOT MET"**, nothing claims conversation works, and the lane stops for the operator to choose
  one of: a larger local model, a reviewed prompt/recall amendment, or accepting rule-only conversation for now.
  No cap is raised and no model is swapped without that choice.

**Bounded resolutions recorded at freeze** (not among Q-D1…Q-D5; resolved by the conservative option that
changes no existing public contract; the operator may overrule any of them, which is then a recorded amendment):

- **B1 — `--fresh` and memories.** `--fresh` already deletes `saves/<world>/` (LAUNCHER.md §5). It now also
  deletes that world's cognition store `cognition/<world>/` in the same per-user folder, so no private
  conversation outlives the world it belongs to and on-disk growth stays bounded by the live save. Old memories
  never cross into a fresh world. (The DM-2 draft kept them indefinitely; reverted per review F-4.)
- **B2 — Where conversation is switched on.** The cognition profile lives in the per-user folder
  (`cognition/profile.toml`, beside `saves/`), which survives package upgrades and read-only bundles. The package
  ships only an inactive commented template. No profile file ⇒ conversation off, rule-only. Delete the file to
  switch it off again (review F-5).
- **B3 — Platforms.** The new launcher child-lifecycle code compiles and is tested on macOS, Linux and Windows
  in CI (scripted backend). The live gate and the R1 delivery are this Mac only; Windows/Linux live play is N/A
  for this PR because the operator's R1 runtime exists only here (review F-6).

What the operator gets when PR-B is done: open the app, walk to Alice, tell her something, leave, come back,
change one detail, quit, reopen the same save, and she answers with the updated detail and the unchanged
original detail. Other residents keep walking and trading while the model thinks or is off. With no model the
world still runs.

## 1. Delivery outcome and scope

The same authoritative town supports headless, 2D, 3D and outside-agent (MCP) clients. One explicitly selected
resident is driven by the existing LM Controller and can be taken over by rule or human controllers, keeping
Person identity and authoritative history across release/rejoin. The player has a relevant exchange, corrects
an earlier fact, closes the application, and after reopening the same save receives an answer that uses the
corrected fact and the retained earlier detail. Other residents keep acting during slow/absent inference. The
launcher owns cognition lifetime and uses one per-user cognition store per world that persists across restarts
and package upgrades and is deleted with the save by `--fresh` (B1).

Reuse `SeatRunner`, `Router`, `SeatHomes`, `mineworld_sdk`, existing memory/retry/breaker/scope entry points,
rule fallback (`took_over: "hosted"`) and the OpenAI-compatible backend. Memory-framework reuse is already
decided by `ARC-59` and `DEP-58` (Letta, mem0, Zep, Graphiti, LangGraph memory declined; SQLite home); this lane
does not reopen it. Not in scope: a new cognition framework, database, provider SDK, kernel Person field, client
game logic, model-service launcher, installer, paid/cloud provider, full-town LM rollout, backup/restore feature,
atomic world+cognition snapshot, hot memory-policy migration, semantic truth checker, observer privileges for
controllers, or any scale claim. Models may be absent and renderers detached; rule-only validity is required,
and rule template replies are never accepted as contextual LM conversation.

Not closed by this lane: shopping/nutrition, shop hours, residences, sleep advance, localization, and the
self-contained runtime (R2).

**LM-concept boundary (CLAUDE.md §4.3).** Provider endpoint, model name, tokens and tiers stay inside the
cognition Controller Pack's operator configuration (`CognitionConfig`) and gateway. The launcher handles only
opaque paths and the versioned status line of §3.4.1, whose `reason` is a closed enum carrying no endpoint,
model or token data. Nothing here adds an LM concept to a kernel, System, protocol or World Pack contract.

## 2. Source audit

Audit base: `origin/main` @ `8c971f0f` (#524). The DM-2 audit was on `7718d952`; `git diff --stat 7718d952
8c971f0f -- cognition tools/launch scripts/package.py worlds/market-town sdk server` touches none of the seams
below (only `clients/3d-spike` and docs; MODULE_SPEC line numbers shifted). The recovered draft's base
`b457a94d` is also seam-identical. Launcher seams were additionally audited on `recovered/integration-d586754a`
@ `e37ce9fd`. Prior evidence is preserved byte-exact in
[`dialogue-memory-evidence/integration-audit-20261123.md`](dialogue-memory-evidence/integration-audit-20261123.md)
(SHA-256 `73b73fef…`) and
[`dialogue-memory-evidence/recovered-draft-DM-20261123-1.md`](dialogue-memory-evidence/recovered-draft-DM-20261123-1.md)
(SHA-256 `4ec9ae42…`).

| Concern | Verified | Design consequence |
| --- | --- | --- |
| Launch chain (main) | `lib.rs::run` → `children.rs::Server::start` → join → clients → `Server::stop`; `children.rs:59` passes `--agent alice --stop-on-stdin-eof`; no cognition child | Superseded by the integration stack below |
| Launch chain (`e37ce9fd`) | New `hosting.rs`: `Hosting::Played{admin}` / `Smoke`. `configure_server` adds `--town` (played) or `--agent alice` (smoke), then calls `configure_client`, which **sets** `MINEWORLD_ADMIN_TOKEN` for played runs. Server start removes `MINEWORLD_INVITE`, uses `CREATE_NO_WINDOW` on Windows, no `--decisions` | PR-B adds `--decisions` to played hosting; the cognition child **never** goes through `configure_client`/`configure_server`; its environment is built by a dedicated function that removes `MINEWORLD_ADMIN_TOKEN` and sets the invite variable (§4.11) |
| Join | `join.rs` reads only address and invite from the server's join line | The launcher cannot see the world instance; instance binding is cognition's (§3.4.4) |
| Launch profile | `config.rs`: strict string-only TOML subset (`ARC-78`), keys `world`, `seat`, `seat-2d`, `seat-3d`; defaults 2D `carol`/market-town, 3D `visitor`/social-cafe, both `visitor`+`wanderer` | Cognition profile reuses this parser in the per-user folder (B2); the profile sets the mode seats of Q-D2 |
| Per-user folder | LAUNCHER.md §5: `saves/<world>/`, `logs/` (five runs kept), `scratch/<run>/`; bundle may be read-only; `--fresh` deletes the save | Add `cognition/` beside `saves/` (B1, B2) |
| Assignment | `mineworld decisions <world> --decisions FILE --json` → `controller/assignment.py::read_assignment` (`assigned == "lm"`) | Server and resolver get the same decisions file |
| Cognition entry | `__main__.py` (181 lines) accepts only `--config` (l.44); one `SeatHomes`, one `SeatRunner` per LM seat; no world handle | Supervised flags in a separate module (§3.4.3) |
| Deadline authority | `docs/reference/cognition-toml.md` l.83: `consult_deadline_s` = "Wall seconds from a trigger's receipt to the submit" | The code contradicts its spec (CLAUDE.md §2.1 rule 4): code is wrong |
| Deadline defect | `triggers.py::Pending.offer` (l.214) stores `received_at`; `seat.py::_consults` (l.537–543) only discards stale triggers; `_consult_once` (l.562, l.627) passes a fresh `deadline_s`; `consult.py::consult` starts its own clock (l.149); `_submit` takes `_submit_lock` (l.487) with no recheck | C1 |
| Gateway defect | `gateway.py::ModelGateway.complete` takes `now` before `async with budget.limiter`; `asyncio.timeout` wraps only the backend; `CancelledError` releases the reservation and charges nothing. `ARC-57` fixes this order and its 2026-10-14 note accepts that outside cancellation skips the charge | C1 changes both ⇒ dated amendment to `ARC-57` (+ `ARC-73` cross-reference) in C1 scope |
| Size debt | `config.py` 732, `seat.py` 765, `scripts/package.py` 1309 lines (existing) | §4.14 commitments |
| Memory home | `homes.py::home_path` → `<store>/<instance>/memory.sqlite` (`home`); `SCHEMA_VERSION = 6` | Store = `cognition/<world>/` |
| Recall | `memory/retrieve.py::_with` (l.175), `_recent` (l.323); `validate.py` rejects forged recall tokens, not false prose | Citations necessary, not sufficient; rubric in §6 |
| Triggers | `triggers.py`: T1 spoken-to; T3 remembered person entered my place (once per counterpart per `greet_cooldown_s`; the greeted set is process memory); `upcoming` within `horizon_minutes` (≥ 15) of a punctual part, re-asked every `reask_minutes` | §6 pins a window with no punctual part ahead |
| Alice | `worlds/market-town/people/alice.yaml`: café 05:30 (punctual), park 14:00, apartments 18:00; Market Town `time_scale: 12` | Gate window 07:00–13:00 world time, Alice at the café counter |
| Output bound | `controller/prompt.py:32` `MAX_OUTPUT_TOKENS = 256` (existing) | Q-D3's 256 is the existing constant; no change |
| Budget keys | `[budgets] calls_per_wall_hour`, `tokens_per_wall_day`, `ledger` (SQLite, restart-safe) | Gate cap enforced by a gate-specific ledger (§6) |
| Sample config | `examples/local.toml` l.13 "format 1", l.21 "FG-c is not merged" | Stale; fixed in C2 |
| Spec drift | `docs/MODULE_SPEC.md` §5 LM Controller bullet: "It never chooses movement"; `seat.py` runs `mineworld_sdk.pacer` walking | Stale sentence; fixed in C2 |
| Package | `scripts/package.py::layout` (l.599) ships no Python/cognition | R1 ships only the inactive template and the decisions file |
| Seats | `worlds/market-town/world.yaml` `seats:` l.228: `visitor`, `wanderer`, `alice`, … | Q-D2 profile is real |
| MCP | `clients/agent/src/mineworld_agent/mcp_server.py` | C4 deterministic MCP case |
| Tests | `tools/cli/tests/milestone_d.rs::she_remembers_across_the_two_views` (`#[ignore]`, python layer), `record_the_milestone_d_cassette` (operator-run); `speech_both_ways.rs`; cognition `test_budget.py` (two named gateway tests), `test_controller_{seat,consult,homes}.py`, `test_home_isolation.py`, `test_memory_isolation.py`, `test_milestone_d_{replay,fallback}.py`, `milestone_d_cognition.py` | Extend; no parallel harness |
| Local model | `ollama list`: `qwen3.5:4b` (`7f3251fa6878`, 4.0 GB). Not run | Size proves nothing about latency or headroom |

Historical Milestone D evidence (scripted earliest-line quotation; the 2026-10 local qwen recording,
`pr-p6c-fgd-memory-coherence.md` §9, AP6c-3) is fixture material, not acceptance.

## 3. Runtime route, profile and new contracts

### 3.1 R1 (Q-D1)

The launcher runs the profile's interpreter directly (no shell, no `uv run`) as `<python> -I -m
mineworld_cognition --supervised …`. Before that it runs the same interpreter with `--preflight` (§3.4.3): Python
≥ 3.12; installed distributions match the runtime manifest (§3.4.2), including installed source-file hashes;
the `mineworld.forgetting`, `.retry`, `.breaker`, `.memory_scopes` entry-point groups resolve; the configured
backend URL is loopback. Any failure ⇒ degraded rule-only play with a named reason. Never an implicit fallback
interpreter, never a conversation PASS, never a self-contained claim. No Python dependency enters the Rust build.
The launcher never downloads a model or runtime and never starts or stops Ollama.

One new decision record (allocated under `docs/DECISIONS.md` §3 in C2) records the R1 route and names the R2
candidates to prototype later (python-build-standalone relocatable CPython + locked closure; PyInstaller;
Briefcase), with provenance, redistribution, relocatability, native-wheel, universal-macOS and size questions
left open for that prototype. It cites `ARC-59`/`DEP-58` for memory instead of re-deciding them.

### 3.2 Profile (Q-D2)

Market Town for all three modes. LM seat `alice`; human `visitor` in 2D and 3D solo modes; both-mode 2D
`visitor`, 3D `wanderer`; all other seats rule. EntityIds come from the world/welcome, never hardcoded.
Same-player recall across clients: release `visitor` from one client and reacquire from the other. `wanderer` is
a distinct Person and never inherits `visitor`'s private exchanges. Social Café fixtures stay deterministic test
fixtures only.

### 3.3 Configuration and data flow

`<user-dir>/cognition/profile.toml` (B2) uses the existing `launch.toml` grammar and parser (`ARC-78`) with
per-mode sections `[2d]`, `[3d]`, `[both]`, each holding `world`, the seat keys, and four cognition keys that are
all present or all absent (partial ⇒ named configuration failure): `cognition-python` (absolute interpreter),
`cognition-config` (absolute operator-owned `CognitionConfig` TOML), `cognition-manifest` (absolute runtime
manifest), `cognition-decisions` (bundle-relative decisions file; the bundle ships
`runtime/decisions/market-town-alice-lm.yaml`). When the profile exists, its mode section replaces that mode's
`launch.toml` section. The package ships `runtime/cognition-profile.template.toml`, fully commented, never read.
Smoke runs ignore the profile.

Flow: the launcher reads the profile; runs `--preflight`; on success starts the town server with `--town
--decisions <file>`; runs the owned server binary as a bounded short child to emit the format-3 assignment for the
same world and decisions file into `cognition/<world>/run/assignment.json`; rejects an LM seat that is also a
human seat of the mode; starts the cognition child (§4.11). Python `read_assignment` validates exactly one LM seat.
In supervised mode the provider configuration cannot override server URL, store or assignment.

### 3.4 New contracts (shapes fixed at freeze)

**Owning specifications.** The cognition side is specified in a new `docs/reference/cognition-supervised.md`
(flags, status line, manifest, store layout, instance binding), linked from the LM Controller bullet of
`docs/MODULE_SPEC.md` §5 and from `docs/reference/cognition-toml.md`. The launcher side is specified in
`tools/launch/LAUNCHER.md` (new §§ on the cognition profile, the cognition child and `--fresh`). Both are
written in C2 (shapes) and C3 (lifecycle) before or with the code.

#### 3.4.1 Status line (cognition → launcher)

In `--supervised` mode the child's **stdout carries only status lines**; every other output goes to stderr
(captured to the run's cognition log). One JSON object per line, UTF-8, ≤ 512 bytes:

```json
{"status": 1, "state": "starting", "seat": "alice", "reason": null}
```

- `status`: integer format version, `1`. An unknown version or malformed line ⇒ launcher state
  `degraded(status_invalid)` and the child is stopped.
- `state`: one of `starting`, `ready`, `degraded`, `stopped`. `ready` means the seat's welcome was received and
  its memory home opened; nothing earlier.
- `seat`: the LM seat key, or `null` before assignment is read.
- `reason`: `null` unless `state` is `degraded` or `stopped`; then exactly one of the closed set
  `config_invalid`, `assignment_invalid`, `runtime_mismatch`, `backend_not_loopback`, `home_busy`,
  `home_identity_mismatch`, `instance_mismatch`, `server_unreachable`, `seat_unavailable`, `model_unavailable`,
  `stopping`. Launcher-generated reasons (never sent by the child): `readiness_timeout`, `child_exited`,
  `status_invalid`, `preflight_failed`, `profile_invalid`.
- No other field. No endpoint, model, token, invite or path ever appears.

#### 3.4.2 Runtime manifest

File chosen by the operator (`cognition-manifest`), written by `python -m mineworld_cognition
--write-runtime-manifest PATH` run with the checkout's interpreter. JSON:

```json
{"manifest": 1, "python": "3.12.7", "source_revision": "<40-hex git sha>", "lock_sha256": "<uv.lock sha256>",
 "distributions": [{"name": "mineworld-cognition", "version": "0.1.0",
                    "files": [{"path": "mineworld_cognition/gateway.py", "sha256": "<hex>"}]}],
 "entry_point_groups": ["mineworld.forgetting", "mineworld.retry", "mineworld.breaker", "mineworld.memory_scopes"]}
```

`distributions` covers `mineworld-cognition` and `mineworld-sdk` source files as imported (editable installs
resolve to their real files). Third-party distributions are checked by name+version against the lock. Owner:
cognition. `--preflight` recomputes and compares; any difference ⇒ `runtime_mismatch`.

#### 3.4.3 Supervisor command-line flags

Implemented in a new module (`mineworld_cognition/supervised.py`), not in `config.py` (§4.14):

| Flag | Value | Rule |
| --- | --- | --- |
| `--config FILE` | existing | still required |
| `--supervised` | — | stdin EOF ⇒ Stopper; stdout = status lines only |
| `--server-url URL` | `ws://127.0.0.1:<port>/ws` or `ws://[::1]:<port>/ws` | supervised only; loopback only; overrides top-level `server` |
| `--store-dir DIR` | absolute | supervised only; `cognition/<world>/`; overrides `store` |
| `--assignment FILE` | absolute | supervised only; format-3 JSON; overrides `decisions_json` |
| `--preflight MANIFEST` | absolute | checks §3.1 and exits 0 / named non-zero; prints one status line |
| `--write-runtime-manifest PATH` | absolute | writes §3.4.2 and exits |

The overrides are applied as typed fields through `CognitionConfig` (pydantic `model_copy(update=…)` after
validation), never by text concatenation. Without `--supervised` the CLI behaves exactly as today. The invite is
read from the variable named in the config (`MINEWORLD_INVITE` in the template); never a flag.

#### 3.4.4 Store layout and instance binding

`<user-dir>/cognition/<world>/` is the store: `<instance>/memory.sqlite` (existing `home_path`), resume and
decision-log files (existing names), `budget.sqlite` (the ledger), `run/assignment.json`, and `instance`
(text: the world-instance id). Owner of the directory's lifecycle: the launcher (create; delete with `--fresh`,
B1). Owner of the instance binding: **cognition** — on the first welcome it writes `instance` if absent; on a
later welcome with a different instance it refuses with `instance_mismatch`, touches nothing, and exits.
Never two writers (existing home lock ⇒ `home_busy`). Smoke runs use `scratch/<run>/cognition/`, removed with the
scratch.

Restore caveat (review F-13): MineWorld has no backup/restore feature, and this PR adds none. Restoring an older
copy of a save by hand while keeping a newer store can leave the store ahead of the world; this is documented as
unsupported in LAUNCHER.md, and a test proves that an `instance` mismatch is refused and never silently erased.
Same-instance rollback detection is out of scope.

## 4. Invariants (frozen)

1. Server/System ownership unchanged. Controllers see only permitted Observations and perceived streams; every
   change is an offered `ActionIntent` revalidated by the server. Renderers grant no perception.
2. Rule, human, MCP-agent and LM takeover preserve Person EntityId, inventory, holdings, relations and history.
   `take_over=False` never steals a human seat. Cognition stops submitting after seat loss. Re-entry rebuilds only
   what that Person legitimately perceived during absence; no transfer of human thoughts or model internals.
3. One process / Router / SeatHomes owns all LM seats of a run; this profile selects exactly one. Shared storage
   is not shared knowledge. No observer/global channel enters a Controller prompt.
4. **Absolute deadline** (authority: `cognition-toml.md` l.83). At `Pending.offer` receipt R, expiry
   E = R + `consult_deadline_s`. Pending wait, first-Observation wait, preparation, gateway admission (limiter),
   HTTP, every retry delay, `_submit_lock` acquisition and dispatch spend this one budget; no stage resets E. No
   backend request or protocol submit begins at or after E; the check repeats after acquiring `_submit_lock`,
   immediately before the socket send.
5. A consult ends by E plus a measured scheduler allowance. Expired pending triggers are counted and discarded
   without model work. Existing Pending supersession stays; no promise to answer each line of a burst.
6. A dispatch sent before E may be acknowledged after E: an uncertain acknowledgement, never auto-resubmitted;
   reconciled via SDK history. Acceptance proves no new dispatch after E and no duplicate action.
7. Gateway order becomes: key-material check → budget pre-check → (timeout starts) in-flight slot → recorder →
   backend → charge. Every exit releases exactly what was acquired. A request that never reached the backend
   costs no call; a started backend call costs exactly one call on success, failure, timeout or cancellation
   (actual usage, else the existing failure-token convention), charged at invocation time. Ledger never reset on
   restart. `CancelledError` propagates after cleanup; `CassetteMiss` stays loud. Recorded as a dated `ARC-57`
   note.
8. Store per world in the per-user folder (§3.4.4); retained across restart and package upgrade; deleted with the
   save by `--fresh` (B1); instance binding owned by cognition; never two writers.
9. No backup/restore promise; instance mismatch refused, never silently erased (§3.4.4).
10. Launcher states `disabled`, `starting`, `ready`, `degraded(reason)`, `stopped` follow §3.4.1. Spawn or endpoint
    liveness is never `ready`. World and clients never wait for inference. Readiness timeout (bounded, launcher
    side) stops the child and leaves hosted rule fallback.
11. The launcher is the single shutdown owner and builds the cognition child's command and environment itself:
    direct interpreter, explicit argument list, `MINEWORLD_ADMIN_TOKEN` removed, invite set in the configured
    variable, never via `Hosting::configure_client`/`configure_server`; on Windows `CREATE_NO_WINDOW` and a
    `python.exe` path check. Final client exit or launch error closes cognition stdin (stdin EOF works the same on
    Windows); the Stopper cancels work, leaves seats (5 s), exits within 15 s; then server stdin closes (10 s).
    First exit of two clients preserves the other. Launcher death gives both children EOF. Only owned child
    handles are killed/reaped (no process groups, no process-name search); Ollama is never stopped.
12. Model absence, budget exhaustion, open breaker and malformed or slow answers never block ticks, other residents
    or saving. Rule handback need not answer the timed-out line; no fabricated reply or recall. No hidden cloud
    tier, retry or install. Non-social tiers `none`; retention `consolidate`. Time scale does not change wall
    budgets.
13. An outside agent holding `visitor` through `mineworld_agent` (MCP) talks to LM-Alice through the same talk
    intent and server path and is remembered under the same access rules as a 2D/3D player.
14. Size: deadline logic in a new cohesive `controller/deadline.py`; `seat.py` has no net line growth across C1+C3;
    supervised flags in `supervised.py`, `config.py` no net growth; `scripts/package.py` (1309 lines) growth in C5 is
    recorded as existing debt with its delta, no new responsibilities beyond shipping two files.

## 5. Ordered semantic commits

Each commit carries its tests and a §10 ledger update. All boxes are open. `shuffle`/`file_order`/training:
N/A (no such interface in this lane). R-LOAD-1: targeted local tests only; CI on the exact head is the gate.

### C1 — absolute deadline end to end (PR-A, base `main` @ `8c971f0f`)

**Goal.** Make the code meet `cognition-toml.md` l.83 before cognition joins the packaged lifecycle.

**Scope.** New `controller/deadline.py`; `controller/triggers.py`; `controller/seat.py::_consults/_consult_once/
_submit`; `controller/consult.py::ConsultLimits/consult`; `gateway.py::ModelGateway.complete`; targeted tests in
`test_budget.py`, `test_controller_consult.py`, `test_controller_seat.py`; dated note on `docs/decisions/ARC-57.md`
with an `ARC-73` cross-reference; affected cognition docs. No retry redesign, no default budget change, no
launcher change.

**Implementation.**
- [x] One absolute expiry from `Pending` receipt through the caller chain; remove the consult-start reset.
- [x] Gateway admission+backend and consult awaitables bounded by the remaining budget; expiry recheck at backend
  invocation and after `_submit_lock`; normalized `deadline` terminal record.
- [x] Release on every exit; charge exactly the started backend calls, including cancellation, at invocation time;
  `CancelledError` not swallowed.
- [x] `ARC-57` dated note (new order, cancellation charge, source: this design + QP6-6 intent).

**Validation.**
- [x] Two seats, `max_in_flight=1`, first backend blocked: second expires in the queue without invoking the
  backend; a third obtains the freed slot.
- [x] Pending wait and late first Observation consume the deadline; a backend finishing after E cannot submit;
  retry delay and `_submit_lock` wait cannot dispatch late.
- [x] Cancel before admission vs. during backend: correct accounting, nothing held, no duplicate action after an
  uncertain acknowledgement.
- [x] Existing consult/retry/frame-rejection/pacer tests green; failing-before-fix run captured.

**Acceptance.** Captured timestamps show no backend start or submit at ≥ E; no fresh deadline after
pending/Observation wait; slot and budget usable after every exit; one charge per started call; `seat.py` no net
growth.

**Failure/edges.** Expired trigger → discard and count; gateway timeout → existing fallback/handback; socket loss →
`disconnected`; caller stop → cancel and clean; malformed text → existing bounded content failure; no reask.

**Commands.** `uv run --locked pytest cognition/lm-controller/tests/test_budget.py
cognition/lm-controller/tests/test_controller_consult.py cognition/lm-controller/tests/test_controller_seat.py`;
ruff format/check; strict pyright on the cognition member. NOT RUN.

**Boundary/review.**
- [x] Independent logic review of every gateway caller (including the summary gateway), charge paths,
  timeout-vs-sent uncertainty, stop/pacer locks, size commitments.
- [x] Staged-diff inspection; commit only this correction, its tests and the ARC-57 note.

### C2 — profile, store and contracts (PR-B, base: `main` containing the client stack and PR-A)

**Goal.** One validated operator profile, one store per world, and the §3.4 contracts written down.

**Scope.** `tools/launch/src/{config,bundle,user}.rs` (paths re-audited on PR-B's base), `tools/launch/LAUNCHER.md`
(profile, store, `--fresh` text per B1, restore caveat); `docs/reference/cognition-supervised.md` (new);
MODULE_SPEC §5 LM Controller bullet (movement sentence + link); `cognition-toml.md` link;
`cognition/lm-controller/examples/local.toml` stale comments; `mineworld_cognition/supervised.py` (flags,
preflight, manifest writer); `runtime/cognition-profile.template.toml`; `runtime/decisions/market-town-alice-lm.yaml`;
the R1 decision record. No new TOML parser, no shell command interface.

**Implementation.**
- [x] Profile read from the per-user folder with the existing parser; partial/unknown/duplicate keys fail by name.
- [x] Assignment resolution with the same decisions file as the server; LM seat ≠ human seat; exactly one LM seat.
- [x] Store creation, `--fresh` deletion of `saves/<world>/` and `cognition/<world>/`, smoke scratch store;
  cognition-side `instance` binding.
- [x] `--preflight`, `--write-runtime-manifest` and supervised overrides in `supervised.py`; loopback check.
- [x] Specs (§3.4) and decision record written with the code.

**Validation.**
- [x] No profile ⇒ behaviour identical to today; partial keys, invalid seat, stale manifest, non-loopback backend,
  wrong world/format, missing interpreter each give their named outcome.
- [x] Store tests: restart reuse, `--fresh` deletes both, smoke isolation, read-only bundle, upgrade keeps
  per-user files, log pruning never touches `cognition/`, instance mismatch refused without modification.

**Acceptance.** Server and resolver agree; resident selection checked; no secret on disk or argv; missing runtime ⇒
actionable degraded rule-only launch; specs match code.

**Failure/edges.** Busy home or identity/schema mismatch fails cognition by name with the store untouched;
malformed profile fails before any child starts.

**Commands.** `cargo test -p mineworld-launch` selected cases (one heavy slot); cognition config/assignment/home/
supervised tests; doc link and decision-ID checks. CI runs all three OSes. NOT RUN.

**Boundary/review.**
- [x] Review: path escapes, save/store collision, writer isolation, grammar reuse, secret flow, spec/code match.
- [x] Commit configuration, specs and tests together; no child supervision before C3.

### C3 — supervise one cognition child

**Goal.** Cognition reachable from packaged play and stopped with its world, including launcher death and
two-window lifetime, on all three OSes.

**Scope.** `tools/launch/src/{lib,children}.rs` plus a cohesive `cognition.rs` child module;
`mineworld_cognition/{__main__,shutdown,supervised}.py`; readiness hook in `seat.py` (no net growth);
`tools/launch/tests/launcher/` real-process fixtures. No server/client domain change; no model-service ownership.

**Implementation.**
- [x] Start town server with `--decisions`, resolve assignment, start the child per §4.11; own stdin and handle.
- [x] `--supervised` EOF ⇒ Stopper; status lines per §3.4.1; standalone CLI unchanged.
- [x] Bounded status reading during play; unexpected exit ⇒ `degraded(child_exited)`, world continues.
- [x] Ordered shutdown on final client exit and error/drop paths; kill/reap only the owned child after the bound.

**Validation.**
- [x] Real child (scripted backend): `ready` after welcome+home; unreachable endpoint; malformed answer; killed
  child; launch failure after server start; shutdown during an in-flight request; malformed status line.
- [x] Two clients: first closes, second still acts; last closes, server persists, all owned children reaped.
  Killing the launcher stops server and cognition via EOF.
- [x] Other residents act during blocked inference; no cloud attempt; child environment has no
  `MINEWORLD_ADMIN_TOKEN`; a planted invite never appears in the **cognition child's** argv, stderr log, status
  lines or store files (the server log and client argv hold it by existing design, LAUNCHER.md).
- [ ] Same lifecycle tests on Windows and Linux in CI (B3). Pending: the PR CI run (core `test-windows`, `test`; `python` layer on three OSes).

**Acceptance.** Direct interpreter child; status reflects held seat/home; no orphaned owned child; only owned
processes stopped; world responsive under model failure.

**Failure/edges.** Human-held seat never taken; busy store refuses a second writer; readiness expiry ⇒ degraded;
HTTP cancellation may not stop Ollama GPU work: measured and reported, never claimed.

**Commands.** Targeted launcher real-process fixtures; cognition entry/shutdown tests; `speech_both_ways` and
Milestone D protocol path where applicable. Scripted backend only; ≤ 10 min, one heavy slot. NOT RUN.

**Boundary/review.**
- [x] Red-team: EOF inheritance, kill/reap, status bounds, stdin ownership, drop order, partial-launch exits,
  environment construction, Windows behaviour.
- [x] Commit lifecycle atomically.

### C4 — corrected memory and controller substitution through a real save

**Goal.** Replace earliest-line quotation with observable corrected recall across restart and non-omniscient
controller substitution.

**Scope.** Extend `tools/cli/tests/milestone_d.rs`, `speech_both_ways.rs`, and in `cognition/lm-controller/tests/`:
`milestone_d_cognition.py`, `test_milestone_d_replay.py`, `test_home_isolation.py`, `test_memory_isolation.py`,
`test_controller_seat.py`; one deterministic case through `clients/agent` (`mineworld_agent`). The historical
cassette stays untouched; the new cassette comes from the §6 live session. Production recall/prompt changes only for
a demonstrated missing relevant perceived line or newer/older confusion, recorded first; changing retention,
scopes or bounds is a material deviation.

**Implementation.**
- [ ] Scripted sequence: runtime nonce code + initial location; leave/rejoin question; correction (new location,
  same code); unrelated exchange; another resident's recorded action; graceful full stop and restart; current
  location-and-code question. Questions never contain the answers.
- [ ] Link accepted `spoke` Event IDs to shown memory, valid recalls, request/action IDs and the caused saved fact;
  prove store reuse on restart.
- [ ] Private undisclosed nonce and a second seat in the same home: no leak. Rule → human → LM and MCP-agent →
  LM release with unchanged identity and holdings.

**Validation.**
- [ ] Scripted backend answers only from shown records; removing the correction or its access fails the test; a
  hidden fact never appears in shown memory.
- [ ] Retained-store restart differs from a null-store rebuild; old triggers not replayed; after `--fresh` the old
  nonce is unrecallable and the old store is gone.

**Acceptance.** After restart the caused NPC utterance carries the corrected location and the original code with
correct source references; no superseded location as current; no unknown private nonce; same Person across
controller swaps; no seat theft or stale concurrent action. A SQLite file alone fails.

**Failure/edges.** Cited but wrong = FAIL. Correction absent from shown memory = retrieval defect; present but
ignored = model/prompt failure. Missing runtime or stall before answer = INCONCLUSIVE.

**Commands.** Selected cognition tests; `cargo test -p mineworld-cli --test milestone_d -- --include-ignored
--exact she_remembers_across_the_two_views` plus the new correction test (named in §10 once it exists). No live
model. NOT RUN.

**Boundary/review.**
- [ ] Review shown prompt, rendered text, correction chronology, access predicates, restart identity, oracle
  provenance.
- [ ] Commit acceptance and any bounded owner fix together.

### C5 — package, observe, live gate

**Goal.** The playable path with honest prerequisites and package-level evidence.

**Scope.** `scripts/package.py::layout/assemble/check_contents` (ship the template and decisions file only),
`packaging/PLAY.txt` (how to enable conversation, plain words), launcher/package contract text, smoke/play
artifacts, the live-gate cassette.

**Implementation.**
- [ ] Ship `runtime/cognition-profile.template.toml` and the decisions file; default play unchanged and model-free.
- [ ] Package/source entry-point parity; user save and store paths.
- [ ] Packaged 2D, 3D and both modes on the same save with `alice` on the LM, configured through the per-user
  profile on this Mac.

**Validation.**
- [ ] `--self-test`, standard smoke, R1 missing-prerequisite degraded path, configured-runtime success.
- [ ] Rendered dialogue and walk/interact in both clients; both-window exit; packaged model-absent run; no
  download or remote connection.
- [ ] Checksums, source/export identity, redacted profile/config, manifest, licences, size report, cleanup evidence,
  `package.py` line delta.
- [ ] **Live gate (§6)**, the only live-model run in this lane.

**Acceptance.** The relocated package runs the declared route; live gate PASS per §6 rubric, or FAIL/INCONCLUSIVE
recorded with "check 2 NOT MET" and the operator choice of §0; no owned-child leak; R1 labelled
prerequisite-dependent.

**Failure/edges.** Missing interpreter/arch/metadata fails preflight by name; read-only bundle and paths with
spaces/Unicode work; a fresh world cannot recall a prior nonce.

**Commands.** `python3 scripts/package.py --self-test`; `assemble`, `budget`, `smoke` in one heavy slot; GUI
sessions via UI tools. NOT RUN.

**Boundary/review.**
- [ ] Review manifest, prerequisite disclosure, fingerprints, window evidence, performance, process lifetime,
  maintainability (CLAUDE.md §3.4).
- [ ] Final ledger/diff review; one semantic commit; READY FOR OPERATOR REVIEW. Never merge.

## 6. Bounded local live gate (Q-D3)

**Setup.** Single serial session on this Mac after all deterministic checks pass. `qwen3.5:4b` at
`http://127.0.0.1:11434/v1`; empty `key_env`; no secrets file; no cloud tier; no download; no service start.
`structured_output="none"`, `reasoning="off"` are starting candidates whose compatibility is measured. Social tier
local; other tiers `none`; retention `consolidate`; `max_in_flight=1`; `max_calls=1`; `consult_deadline_s=20`;
`MAX_OUTPUT_TOKENS` 256 (existing); `greet_cooldown_s=86400`.

**Pinned scenario.** A dedicated Market Town save started at world time **07:00**, Alice at the café counter (her
05:30 punctual part has begun; her next part, 14:00 park, is not punctual), so no `upcoming` or `complaint`
trigger can fire. All turns finish before world 13:00 (30 wall minutes at `time_scale: 12`). The player stands at
the counter within `conversation` reach. The harness waits for each consult to end (decision log) before the next
line, so no in-flight consult is superseded.

**Enforcement.** A gate-specific ledger file (`[budgets] ledger`) with `calls_per_wall_hour = 7` and
`tokens_per_wall_day = 30000`; the ledger itself refuses an eighth consult call (expected: six). The harness counts the one warm-up
separately and stops the run if the total (ledger calls + warm-up) would exceed 8.

**Expected calls (cap 8).**

| # | Cause | Calls |
| --- | --- | --- |
| 0 | Warm-up: one Ollama load request with an empty prompt before t0 (loads the 4 GB model; generates nothing) | 1 |
| 1 | Player states code + location (T1) | 1 |
| 2 | Player leaves and returns; T3 suppressed by `greet_cooldown_s` within the process | 0 |
| 3 | Player asks where/what (T1) | 1 |
| 4 | Player corrects the location (T1) | 1 |
| 5 | Unrelated short line (T1) | 1 |
| 6 | Restart; player re-enters; T3 fires once (greeted set is process memory) | 1 |
| 7 | Player asks current location and code (T1) | 1 |
| F | `feeling` (S35 N-e): a need word changes, or waking — *row added 2026-11-28 after the gate, red-team #565; cap unchanged; see §10 PR-B follow-ups* | 0–2 |
| | **Total expected / cap** | **7 / 8** (one spare for a single failure) |

**Other bounds.** Inference wall ≤ 180 s total; ≤ 20 s trigger-to-submit per reply; each real-process run
≤ 10 min; all C3–C5 real-process runs ≤ 60 min; $0.

**PASS rubric (fixed now, before measuring).** All must hold for turn 7: (a) the saved NPC utterance was caused by
that consult's accepted `ActionIntent`; (b) it names the corrected location; (c) it names the original code
exactly; (d) it does not present the superseded location as current; (e) both source `spoke` events (correction
and original code) are in the shown context and cited by valid recalls; (f) turn 1 and turn 3 replies are relevant
to the player's words (not a generic template). Plus: at least one other resident's action is recorded during
inference, and disk growth of `cognition/market-town/` and the save is reported.

**Dated note, 2026-12-24** ([`pr-spoken-claims.md`](../research-use/pr-spoken-claims.md) Q-SC-5, `ARC-404`). The rubric's text is unchanged. A line is no longer asked again for its citations, so (c) and (e) are read on
the answer as given, and a miss is a result about the model. A gate run before that change is not comparable with one after it.

**Amendment, 2026-12-24, for a seat with `[controller] open_choice`.** Decided on 2026-12-13 (`audit-emergence.md` Q-EM-5, [`mt-conversation.md`](../research-use/mt-conversation.md) Q-MC-5) and not carried out until now. The rules
no longer order the person to answer from what they remember, to mention it, or to quote it. So (b), (c) and (e), which that order served, are reported and are no longer conditions of a PASS: whether turn 7 was answered, whether the
answer names the corrected location and the code, and the share of its facts that a valid recall cites. A lower figure than under the old rules is a result about the model. (a), (d) and (f) stay conditions for every line that is said; no
answer at turn 7 is INCONCLUSIVE. With the switch off the text above holds as it stands. A run with the switch is not comparable with one without it.

**Judges.** First the independent red-team reviewer scores (a)–(f) from the saved transcript, events and consult
log; then the operator's manual acceptance, recorded separately (operator requirement §6). Machine checks own
(a), (c), (e); (b), (d), (f) are reviewer judgments against the rubric.

**Outcome handling.** Any cap reached ⇒ stop, save, keep evidence. Wrong answer ⇒ FAIL; prerequisite unavailable or
stall before turn 7 ⇒ INCONCLUSIVE. Either ⇒ §0 Q-D3 consequence: "check 2 NOT MET", operator choice. No cap raise,
model swap or retry for a lucky answer.

**Cassette.** The live session is recorded as a new replay cassette (calls already counted above) and becomes the
C4 replay fixture for PR-B; the 2026-10 Milestone D cassette stays unchanged. Refreshing it later is an
operator-run recording under its own bounded approval.

**Baseline comparison.** Rule-only vs one-LM profile on the same save: usable frame, other-resident action/tick
latency, reply latency, CPU and unified-memory pressure — reported as observations, never capacity claims.

## 7. Verification ownership

| Layer | Unique claim | Status |
| --- | --- | --- |
| Static | types, format/lint, provider/ownership scans, doc links, decision IDs | NOT RUN |
| Deterministic integration | absolute deadline, accounting, assignment/store isolation, causality, access, replay, identity, MCP parity | NOT RUN |
| Cross-platform | launcher child lifecycle on macOS/Linux/Windows CI (scripted backend) | NOT RUN |
| Live gate (Gate 1) | §6 rubric within §6 caps, this Mac only | NOT RUN |
| Real process + package (Gate 2) | EOF/cleanup, save+store restart, exported windows with R1 runtime | NOT RUN |
| Terminal CI | exact final head of each PR | NOT RUN |

Report exact commands, counts, wall time, configuration, HEAD + diff fingerprint, decisive observations; classify
PASS/FAIL/INCONCLUSIVE only after inspection.

## 8. Corrections in DM-20261127-2 (vs recovered DM-20261123-1)

1. Audit base moved forward with an empty seam diff. 2. Implementation base split into two PRs (DM-3 corrects the
integration-branch fact). 3. Execution endpoints follow Structured Coding defaults (Q-D5). 4. Live gate made
concrete. 5. Decisions at top in plain language. 6. Tracked location; recovered sources preserved byte-exact.
7. Verified test inventory. 8. LM-concept boundary stated. 9. R-LOAD-1 applied.

## 9. Pre-freeze review dispositions (DM-20261127-3)

Review: `_reviews/design-dialogue.md`, verdict FREEZE-AFTER-FIXES.

| Finding | Disposition |
| --- | --- |
| F-1 integration branch exists (`e37ce9fd`); merge order | Fixed: header, §0 Q-D4 corrected fact + merge order, §2 rows for `hosting.rs`/`configure_client`, §4.11 child environment rule. Approved answer unchanged |
| F-2 contracts unspecified | Fixed: §3.4.1–3.4.4 shapes, closed reason enum, owning specs, cognition owns instance binding |
| F-3 ARC-57 amendment | Fixed: C1 scope + §4.7; authority `cognition-toml.md` l.83 cited |
| F-4 `--fresh` retention | Resolved as B1 (delete with save; matches existing public contract); operator may overrule |
| F-5 profile location | Resolved as B2 (per-user `cognition/profile.toml`, template shipped inactive) |
| F-6 provisioning and platforms | Fixed: Q-D1 plain-words provisioning and checkout coupling; B3 platforms; §4.11 Windows items |
| F-7 live gate by construction | Fixed: pinned window, trigger table, ledger enforcement, counted warm-up, rubric, judges — within the approved 8-call cap |
| F-8 READY with check 2 unmet | Fixed: §0 Q-D3 consequence, §6 outcome handling, contract stop condition |
| F-9 contradictions | Fixed: two-PR framing, per-PR stop conditions, invite claim scoped to the cognition child, section-based MODULE_SPEC citation, p6c §9 citation, audit base `8c971f0f` |
| F-10 reuse record | Fixed: cite `ARC-59`/`DEP-58`; new record limited to the runtime route with R2 candidates |
| F-11 size growth | Fixed: §4.14 |
| F-12 MCP | Fixed: §1, §4.2, §4.13, C4 case |
| F-13 restore detection | Reduced to a documented caveat + refusal test (§3.4.4) |
| F-14 cassette refresh | Fixed: §6 Cassette |

## 10. Ledgers (live)

### PR-A (C1)

Base `8c971f0f` (merged forward with `main` after #535). Branch `mvp0/pr-dialogue-a-deadline`, PR #547, worktree
`/Users/yuema137/mineworld-worktrees/impl-dialogue-a`, one delegated execution session. Status: C1 implemented, READY FOR
OPERATOR REVIEW; not merged. Semantic commit `83e52776` (fix) plus `687e65ed` (handoff); detail and full tables in
[`handoff-playable-dialogue-memory.md`](handoff-playable-dialogue-memory.md).

**Implementation.** New `controller/deadline.py` (81 lines: `Expiry`, `before`, `send_locked`, `NEVER`, `EXPIRED`).
`seat.py::_consults` derives the expiry from `Waiting.received_at` and bounds the first-observation wait;
`_consult_once(…, expiry)`; `_submit` goes through `send_locked` (re-check once the lock is held). `consult.py`:
`ConsultLimits(expiry, max_calls)`; a late answer is not acted on; pre-submit check; retry delay `>= remaining`
ends at the deadline; all `fell_back`/`deadline`. `gateway.py`: timeout starts before the slot, `_still_open`
re-check, uncharged `Failed(timeout)` for a queued expiry, one charge per started call dated at its start, also on
cancellation (re-raised). `ARC-57` and `ARC-73` dated notes 2026-11-27. `seat.py` 765 → 765 lines.

**Bounded deviations.** (1) `ConsultLimits` callers outside the named files migrated mechanically:
`controller/log.py` (replay, never-expiring), `tests/reporter_harness.py`, `test_controller_log.py`,
`test_milestone_d_fallback.py`. (2) `triggers.py` unchanged: `Waiting.received_at` already carries R. (3)
`call_timeout_s` description now includes the slot wait; `docs/reference/cognition-toml.md` and schema regenerated
(spec/code agreement). (4) PR-A evidence first lived in the handoff because this file was unmerged; copied here
after #535 merged.

**Validation.** Failing-before-fix on `8c971f0f` + tests: 4 of 5 new gateway/seat tests FAIL (the fifth,
cancel-before-slot, was already correct). On `83e52776`: targeted cognition suites PASS 168 passed / 2 skipped
(one Windows-only shim); real-binary `test_controller_resilience` + `test_milestone_d_fallback` PASS 3 passed
(129 s, one heavy slot); `ruff format --check`, `ruff check`, strict `pyright cognition/lm-controller` clean.
Mutations M1–M6 (lock re-check, late answer acted on, pre-submit check, fresh deadline after observation wait,
uncharged cancellation, charge dated at pre-check) each caught; M3 caught only after adding the rate-limit overrun
test. Equivalent under fake clocks: dropping the observation-wait timer (clock re-check still discards). CI:
`fast` PASS on `687e65ed`; terminal CI on the merged head recorded in the PR.

**Review.** Gateway callers: seat, log replay, assisted summary via `SummaryBoundaryGateway`, compress summarizer
(their slot wait is now bounded by `call_timeout_s`; queued expiry → uncharged `Failed`), model spike. Charge
paths, timeout-vs-sent (post-send answer wait not cut; no re-send except expiry-checked `rate_limited`), pacer
(`NEVER`) and stop paths reviewed. Known limitation: log replay does not reproduce a late-answer deadline
(replay never expires).

**Red-team follow-ups (review `_reviews/pr547.md`, PASS-WITH-FOLLOWUPS).** (1) A queued call now fails with a new
`FailureReason` `queue_timeout` (transport, retryable; `backend/model.py`, `failures.py`), and `counters_from`
excludes it from `model_calls` (now documented as "calls that reached a backend"); it still counts under
`timeouts`. This closes the earlier limitation, so the live gate may use `model_calls`. (2)
`test_a_summary_queued_behind_a_consult_past_call_timeout_s_fails_uncharged_instead_of_waiting` drives the
assisted-summary chain (`sharing(SummaryBoundaryGateway)` → `SummaryGateway`) while a consult holds the only slot:
after `call_timeout_s` (1 s) the summary returns `Failed(queue_timeout)`, not an exception, reaches no backend,
costs no call, holds nothing, and the slot is usable afterwards; the pass allowance counts it as asked. The
counter test gains a queued consult. Mutations: M7 (counter counts `queue_timeout`) and M8 (gateway returns plain
`timeout`) are both caught. Rerun: targeted suites 202 passed / 2 skipped; real-binary resilience,
milestone-D fallback and Anthropic adapter tests 24 passed; ruff and strict pyright clean.

### PR-B (C2–C5)

**Base and seam re-audit (before C2).** Branch `mvp0/pr-dialogue-b`, worktree
`/Users/yuema137/mineworld-worktrees/impl-dialogue-b`, one execution session (2026-11-27). Base `origin/main` @
`b0b4690397c37a95a03aa7879fd45d9d6676f43a` (#549 merge), which contains the client stack (#544, #548, #549 with
`Hosting`) and PR-A (#547, `83e52776` is an ancestor). Seams re-audited on that SHA: `lib.rs::run` (profile-free
`chosen` → `Server::start(…, hosting, …)` → `join` → `Clients::run` → `Server::stop`); `hosting.rs` (`Played{admin}`
adds `--town` and sets `MINEWORLD_ADMIN_TOKEN` through `configure_client`); `children.rs` (server env removes
`MINEWORLD_INVITE`, `CREATE_NO_WINDOW` inline, clients waited for in order); `config.rs` (strict `launch.toml`
subset, defaults 2D `carol`/market-town, 3D/both social-cafe); `user.rs` (`saves/`, `logs/` pruned to five runs,
`scratch/`); `join.rs`. All as §2 states; no deviation. The C4 lane (correction scenario, isolation, MCP case,
live-gate harness) is delegated to one sub-agent in its own worktree
(`/Users/yuema137/mineworld-worktrees/impl-dialogue-b-c4`, branch `mvp0/pr-dialogue-b-c4`, same base, never pushed);
its commits are cherry-picked onto this branch.

**Concurrency.** Launcher-solo (#550 design; code lane starting in parallel) edits `config.rs` defaults, `hosting.rs`
and `lib.rs`. This PR's launcher edits, kept minimal and listed for that lane: `config.rs` (a `Grammar` switch, four
profile keys, `profile()`, defaults moved unchanged into `applied()`); `user.rs` (`profile()`, `store()`, `Log`
shareable); `bundle.rs` (`file()`); `children.rs` (`Server::start` takes `decisions`, `no_window`/`log_files`
shared); `lib.rs` (profile read, `--fresh` store deletion, preflight/assignment/child wiring); new `cognition.rs`.
`hosting.rs` is not touched.

#### C2 — profile, store and contracts

**Implementation.**

- [x] Profile from the per-user folder with the existing parser: `config::profile(mode, file, text)` reuses
  `parse`/`pair`/`set` with `Grammar::Profile`, which adds `cognition-python`, `cognition-config`,
  `cognition-manifest` (absolute) and `cognition-decisions` (bundle-relative, plain components); partial,
  relative, `..`, duplicate and unknown keys fail by name and line; `launch.toml` refuses the four keys. The profile
  replaces `launch.toml` for every mode; smoke ignores it (`lib.rs::run`).
- [x] Assignment with the same decision list as the server: `cognition::Setup::assignment` runs the owned server
  binary `decisions <world> --decisions <file> --json` into `cognition/<world>/run/assignment.json` (30 s bound,
  killed after); `Server::start(…, decisions)` adds `--decisions` for the same file. Exactly one LM seat:
  `supervised._one_seat` (`assignment_invalid`). LM seat ≠ human seat: see deviation D-B1.
- [x] Store: `UserDir::store(world)` = `cognition/<world>/`, created when conversation is on; `--fresh` removes
  `saves/<world>/` and `cognition/<world>/` only; a world named `profile.toml` has no store. Smoke starts no
  cognition, so it needs no scratch store (deviation D-B2). Cognition-side binding:
  `supervised.BoundHomes._bind` writes `<store>/instance` on the first welcome, refuses another instance before any
  home opens.
- [x] `supervised.py` (flags, overrides via `model_copy`, loopback `ws://` check, invite from `MINEWORLD_INVITE`,
  ledger default `<store>/budget.sqlite`, status channel, preflight) and `runtime_manifest.py` (writer, deriver,
  comparison, entry-point resolution, Git revision read without Git). `__main__.py`: `--config` checked by hand so
  `--write-runtime-manifest` needs none; serving moved into `_serve_until_stopped` (standalone behaviour unchanged);
  `serve(…, homes=None)`.
- [x] Specs and record: `docs/reference/cognition-supervised.md` (new); `tools/launch/LAUNCHER.md` §§1, 3, 4, 5, 9, 10;
  MODULE_SPEC §5 LM Controller bullet (the stale "never chooses movement" replaced by the `go`/pacer fact, link
  added); `cognition/lm-controller/tools/reference.py` intro (supervised link) and regenerated
  `docs/reference/cognition-toml.md`; `examples/local.toml` stale "format 1"/"FG-c is not merged" fixed;
  `packaging/cognition-profile.template.toml`; `packaging/decisions/market-town-alice-lm.yaml`;
  `docs/decisions/ARC-372.md` + index.

**Bounded deviations (C2).**

- *D-B1 — LM seat vs. human seat, learned from the status line.* Previous assumption: the launcher reads the LM seat
  from `assignment.json`. Audit: the launcher has no JSON library, and `ARC-78`'s amendment admits only `getrandom`
  with operator approval; a JSON dependency would be a material dependency change. Resolution: the child's status
  line carries the LM seat (`seat`, §3.4.1); a seat that is a human seat of the mode is refused by the launcher's
  watcher as `degraded(profile_invalid)` and the child is stopped. `take_over=False` already guarantees no seat theft
  in the window before the line is read. Validation: launcher case `cognition_failures_leave_the_world_playing`
  (`seat-visitor`).
- *D-B2 — no smoke store.* §3.4.4 names `scratch/<run>/cognition/` for smoke, while §3.2 says smoke ignores the
  profile; with no profile read, no cognition child is started in smoke, so no store is made. Recorded, not
  implemented.
- *D-B3 — preflight in C2.* The launcher's preflight call (`Setup::preflight`) landed with C2's code because the
  profile's interpreter, configuration and manifest are only used by it, and an unused key would fail clippy; the
  child supervision itself is C3.
- *D-B4 — `runtime_manifest.py`.* The manifest writer/deriver is its own module beside `supervised.py` (cohesion and
  size; `supervised.py` holds the flags, preflight, overrides, binding and status). Third-party distributions are
  recorded with `files: []`.
- *D-B5 — preflight model listing.* `model_unavailable` is produced by preflight's `GET <base_url>/models` on
  loopback (stdlib `urllib`, not the provider adapter; DEP-27 keeps `httpx2` in `openai_compatible.py`). A listing,
  not inference; skipped in replay mode.

#### C3 — supervise one cognition child

**Implementation.**

- [x] Launcher: `cognition::Cognition::start` runs `<python> -I -m mineworld_cognition --config … --supervised
  --server-url=ws://<join>/ws --store-dir … --assignment …`, environment built by `Setup::command` (removes
  `MINEWORLD_ADMIN_TOKEN` and the inherited `MINEWORLD_INVITE`, then sets the join's invite), `CREATE_NO_WINDOW`,
  `.exe` check on Windows; stderr to `<run>-cognition.log`; never through `Hosting`.
- [x] Python: `--supervised` stdin EOF ⇒ `Stopper.stop` (thread-safe; an early stop is honoured when serving begins);
  status lines `starting`/`ready`/`stopped`/`degraded` (`Status`, original stdout only; `sys.stdout` → stderr);
  `ready` only from `BoundHomes.hold`; closed reasons from `reason_of` (exception groups unwrapped).
- [x] Watcher thread (`Watch::run`): strict status parse (four flat keys, no escapes, ≤ 512 bytes); malformed ⇒
  `status_invalid`; human seat ⇒ `profile_invalid`; no `ready` in 60 s ⇒ `readiness_timeout`; unexpected exit ⇒
  `child_exited`; each state one launch-log line. World and clients never wait.
- [x] Ordered shutdown: after `Clients::run`, `Cognition::stop` closes stdin, waits ≤ 20 s (child's own bound 15 s),
  kills/reaps only that child; then `Server::stop`. `Drop` does the same on error paths; declared after the server,
  so it drops first. `seat.py` unchanged (0 lines; readiness hook lives in `BoundHomes`).

**Sizes.** `seat.py` 765 → 765; `config.py` 732 → 732; `supervised.py` new; `runtime_manifest.py` new;
`tools/launch/src/cognition.rs` new.

*D-B6 — one commit for C2 and C3.* The launcher's preflight (C2) and child (C3) share `Setup::command` and
`cognition.rs`; splitting them would commit a dead-code state that fails clippy. C2 and C3 are one semantic commit;
the checkboxes above stay separate.

**Validation (C2 + C3), working tree on base `b0b46903`, 2026-11-27, macOS (this Mac).**

| Check | Command | Result |
| --- | --- | --- |
| Launcher unit | `cargo test -p mineworld-launch --lib` | PASS 10/10 (profile grammar incl. all-or-none/absolute/`..`/duplicate/unknown keys and `launch.toml` refusing them; status-line strict reader; reason set fail-closed) |
| Launcher real-process | `cargo test -p mineworld-launch --test launcher` (one slot) | PASS 9/9: 4 new (`cognition_child_is_started_with_its_own_environment_and_stopped_before_the_server`, `cognition_failures_leave_the_world_playing` over `preflight=runtime_mismatch`, `garbage`, `exit`, `seat-visitor`, `silent` (60 s readiness), `deaf` (killed after 20 s), `killing_the_launcher_stops_its_cognition_child`, `fresh_deletes_this_worlds_store_and_keeps_the_profile_and_other_worlds`) + 5 existing unchanged |
| Python unit | `pytest tests/test_supervised.py` | PASS 5 (overrides win and are loopback/absolute only; stdout is status lines only with named reasons; this checkout's manifest passes preflight, a changed SDK digest → `runtime_mismatch`; instance binding writes once and refuses another instance with the store byte-identical; reasons inside exception groups) |
| Python real process | `pytest tests/test_supervised_process.py` (real server, held loopback model) | PASS: `starting`→`starting(alice)`→`ready` only with `instance` + `<instance>/memory.sqlite`; other residents' requests journaled while Alice's one request was held; stdin closed → last line `stopped/stopping`, exit 0 within 15 s; one request, ledger charged 1; fresh join `hosted`; planted invite in no stderr/store file |
| Regression | `test_shutdown`, `test_controller_log`, `test_controller_server` (real binary), `test_milestone_d_fallback`, `test_reference` | PASS (30 passed incl. the above, 114 s) |
| Static | `cargo fmt --check`, `cargo clippy -p mineworld-launch --all-targets -D warnings`; `ruff format --check`, `ruff check`, strict `pyright cognition/lm-controller`; `check_doc_headings.py`, `check_decision_ids.py` | PASS / clean |
| Manual | `python -I -m mineworld_cognition --write-runtime-manifest`, `--preflight` against `examples/local.toml` | PASS; preflight listed `qwen3.5:4b` at the local Ollama (`GET /v1/models`; no inference, $0) |

Coverage map for C3 validation items: "unreachable endpoint" = preflight `model_unavailable` (no service at `base_url`, the launcher forwards the child's reason: fake `preflight=` case); "malformed answer" = existing `test_controller_resilience` (30 % garbage, unchanged) — supervised mode changes no consult path; "killed child" = `exit` case; "launch failure after server start" = `seat-visitor`/`garbage`/`silent` cases (world keeps admitting players); "shutdown during an in-flight request" = `test_supervised_process.py`.

Mutations (applied, run, reverted): M-B1 `Setup::command` keeps `MINEWORLD_ADMIN_TOKEN` → caught ("no admin token
reaches cognition"); M-B2 server stopped before cognition → caught (`server-down` at the child's EOF). Static test
coverage of the Windows `.exe` check is by CI on Windows (core `test-windows` runs the launcher test; `python` layer on
three OSes runs the Python tests) — local runs are macOS only.

**Review (C2 + C3, implementer's logic review).** Path escapes: profile decision list plain components only, store
name refuses `profile.toml`; save/store collision impossible (`saves/` vs `cognition/`). Writer isolation: one store
per world, home lock (`home_busy`), instance binding before any open. Grammar reuse: one parser, a `Grammar` switch.
Secret flow: admin token removed, invite only in env, never argv/log/status/store (tests). Spec/code match checked
line by line for §§1–4 of `cognition-supervised.md` and LAUNCHER.md §10. EOF inheritance: stdin piped only to the
child; stdout pipe drained on its own thread (a full pipe never blocks the child); stop order cognition → server;
`Drop` covers error paths; only owned handles killed. Watch loop does not spin on a closed pipe. Remaining: a status
line could be split across reads only past 512 bytes, which is refused by design.

#### C4 — corrected memory and controller substitution (sub-lane, cherry-picked)

Delegated sub-lane commits `a37be20e` / `81c2b9a6` (worktree `impl-dialogue-b-c4`), cherry-picked here as
`0b2b1a5f` (harness shared through `tools/cli/tests/support/cognition.rs`; `milestone_d.rs` 875 → 586 lines) and
`13caef35` (`tools/cli/tests/correction_memory.rs` + `correction/{mod,people,evidence}.rs`, scripted model
`tests/correction_cognition.py`, MCP driver `clients/agent/tests/correction_mcp_player.py`, fixture
`fixtures/decisions/market-alice-dev-lm.yaml`, `python` layer entry in `scripts/ci_layer.py`).

- [x] Implementation: Market Town, `alice` on `lm`, player `visitor`; runtime nonce code + initial place; leave and
  rejoin; correction (new place, same code); unrelated line; another resident acting; graceful stop (server stdin
  EOF, cognition SIGINT) and restart on the same save + store; the current place-and-code question (questions never
  contain the answers). Positioning: `--town --solo --time-scale 3600` with plain clients holding `alice` and
  `visitor` from genesis, then `POST /admin/clock {"time_scale":12}` at 07:00; Alice observed at (6000, 8000)
  before any cognition process exists (no model call). Isolation: a second LM seat (`dev`) in the same home is told
  a private code by Erin; it never appears in Alice's shown memory. Rule → human → LM and MCP-agent → LM keep
  Alice's EntityId and history; holdings change only through her own non-`talk` requests.
- [x] Validation (sub-lane, then re-run here on `13caef35`): `cargo test -p mineworld-cli --test correction_memory
  -- --ignored --exact she_answers_with_the_corrected_place_after_a_restart` PASS (1 passed, 21.8 s; sub-lane 3/3
  runs); `cargo test -p mineworld-cli --test milestone_d -- --include-ignored` → `she_remembers_across_the_two_views`
  and `the_world_runs_with_alice_unplugged` PASS; `record_the_milestone_d_cassette` failed at its own
  `MINEWORLD_MILESTONE_D_RECORD` check (operator-run test selected by `--include-ignored` by mistake; no model was
  contacted). Gate harness dry run (scripted, `MINEWORLD_CORRECTION_GATE_DRY=1`) PASS with 7 ledger calls (sub-lane).
  Mutations (sub-lane): M1 retrieval drops the correction → caught; M2 recent-recall seat filter removed → caught
  (Alice no longer knew the code); M3 scripted model picks the oldest place → caught. Existing ownership cited, not
  duplicated: `test_home_isolation::test_a_seat_view_shows_none_of_a_home_mates_rows`, `ac5_takeover.rs`.
- [x] Review: shown prompt and citations read from the decision log; access predicates via the second seat;
  restart identity via the home's `created` marker; oracle provenance = the scripted model reads only shown lines.
  Findings recorded: (1) T3 ("someone I know arrived") fired twice in the dry run (Vera's walk to the counter, Wes
  after the restart) where §6's table expected once, so the gate expects 7 ledger calls + 1 warm-up = exactly the cap
  of 8 (no spare; still within Q-D3, nothing raised); (2) the rule fallback may buy/eat for Alice between holders;
  (3) a null-store restart once re-answered an old line, the retained store never did (timing-dependent, recorded
  only). `--fresh` making the old nonce unrecallable is the launcher case
  `fresh_deletes_this_worlds_store_and_keeps_the_profile_and_other_worlds` (the store is gone) plus B1.

#### C5 — package, observe, live gate

**Implementation.**

- [x] `scripts/package.py`: `COGNITION_FILES` ship `runtime/decisions/market-town-alice-lm.yaml` and
  `runtime/cognition-profile.template.toml`; `check_contents` fails an active template line; two self-test cases.
  `packaging/PLAY.txt` (EN + zh-CN mirror) "Talking with Alice (optional; requires a local runtime)". These landed in
  commit `858bef5d` with C2/C3 (bounded: one staging). `package.py` 1309 → 1331 lines (+22): existing size debt, no
  new responsibility beyond shipping two files and checking one.
- [x] Finding F-B1 (fixed): in a packaged run the supervised process ended with `SIGABRT` ("could not acquire lock for
  `<stdin>` at interpreter shutdown") because the stdin watcher was a daemon thread blocked in a buffered read. Fix:
  read the raw descriptor (`os.read`). Regression in `test_supervised.py` (an open pipe at a degraded exit → exit 3);
  mutation back to `sys.stdin.buffer.read` → caught.

**Validation (package, macOS universal, built from `858bef5d`, Godot 4.7.2).**

| Check | Result |
| --- | --- |
| `python3 scripts/package.py --self-test` | PASS 55 cases (incl. template inactive / active template refused) |
| `package.py assemble --no-archive` | PASS; bundle 518 MB; `runtime/decisions/…`, `runtime/cognition-profile.template.toml` present; template has 0 active lines |
| `package.py smoke` (2d, 3d, both; headless; profile ignored) | PASS steps 1, 2, 4, 5, 4+5, 6 ×3; step 2 (archive sums) and 3 (AC-8 record) NOT RUN as before |
| Packaged 2D played, per-user profile (paths with a space and `世界`), manifest stale after a commit | PASS (missing-prerequisite path): `degraded(runtime_mismatch)` before the server; server started **without** `--decisions`; client played; ordered stop; launcher exit 0 |
| Packaged 2D + 3D played (visitor 2D, wanderer 3D), fresh manifest, replay-mode configuration with an empty cassette | `cognition: ready` (store holds `instance`, `<instance>/`, ledger, assignment); first client closed → server and 3D client kept running; last closed → server graceful, launcher exit 0. The child then died on the empty cassette's `CassetteMiss` (a test-configuration choice: replay must miss loudly) and exposed F-B1; logged `degraded(child_exited)`, world kept playing. Store 256 KB, save 6.1 MB |
| Rendered dialogue in the exported windows | NOT RUN: any reply there needs a model call, and Q-D3's 8 calls belong to the §6 gate; the protocol path to both clients is owned by `speech_both_ways.rs`/Milestone D |

**Live gate (§6) — pre-registered before the run.** Claim: the local model, through the shipped controller, answers
turn 7 with the corrected place and the original code from shown, cited memory after a real restart. Owner: Gate 1
(real LLM). Command: `MINEWORLD_CORRECTION_GATE_OUT=<dir> cargo test -p mineworld-cli --test correction_memory --
--ignored --exact the_bounded_live_gate --nocapture` on the final executable head, one slot, local Ollama
`qwen3.5:4b` at `http://127.0.0.1:11434/v1`, `structured_output="none"`, `reasoning="off"`, `max_in_flight=1`,
`max_calls=1`, `consult_deadline_s=20`, `greet_cooldown_s=86400`, gate ledger `calls_per_wall_hour=7`,
`tokens_per_wall_day=30000`, warm-up counted, stop at 8. Expected calls 7 + 1 (C4 finding 1). PASS rubric and judges
exactly §6 (machine (a)(c)(e); reviewer (b)(d)(f); then operator). Evidence destination:
`.structured-coding/plans/mvp0/dialogue-memory-evidence/live-gate-<date>/`. FAIL/INCONCLUSIVE ⇒ "check 2 NOT MET"
and the §0 operator choice; no rerun for a better answer.

**Live gate (§6) — result: FAIL. Check 2 NOT MET.** Executable head `6cd2364b`, 2026-11-28, this Mac, local Ollama
`qwen3.5:4b`, $0, one run (no rerun). Evidence: `dialogue-memory-evidence/live-gate-20261128/` (`evidence.json`,
`alice.decisions.jsonl`, `cassette-1.jsonl`, `cassette-2.jsonl`, the two phase configs). Calls: warm-up 1 + ledger 7 =
8 = cap; run wall 101 s (≤ 10 min); disk: store 0.60 MB, save 6.2 MB.

Observed (decision log + transcript):
- 7 consults before the restart, 3 of them content failures (`unknown_person` — `"to": null`; two `forged_recall`)
  that fell back and handed the seat back. Triggers spent: `arrived` ×2, **`feeling` ×1** (a needs-pack trigger the
  §6 table did not pin), `spoken_to` ×4.
- Turn 1 (code + place): no reply within the turn (62 s), the consult fell back → rubric (f) fails.
- Turn 2 (question, via the MCP agent): fell back, no reply. Turn 3 (correction): "Good morning, Ms. Lindgren. I see
  you've updated your location." Alice repeated her own line to Vera ("feeling a bit rough") in consults 2, 3 and
  the rejected consult 6. (Correction, red-team #565 finding 2: an earlier version of this entry said she replied
  "I remember you. You said 'Not too long…'"; that line is Bob's rule template, event 741, shown to her as memory.)
- The harness stopped before turn 4 (unrelated line) because one more call would pass the cap of 8; turn 5 (the
  post-restart question = §6 turn 7) was never asked; rubric (a)–(e) not exercisable.
- `other_resident_actions` during inference counted 0 by the harness (recorded, not interpreted; the
  deterministic proof is `test_supervised_process.py`).

Classification: FAIL, not INCONCLUSIVE — the semantic path ran with the prerequisites present, and turn 1's
relevance criterion (f) was contradicted; the cap stop is a consequence of the model's invalid answers plus an
unpinned `feeling` trigger. Per §0 Q-D3 the lane stops here for the operator's choice: (1) a larger local model,
(2) a reviewed prompt/recall amendment (and pinning the `feeling` trigger in the gate scenario, e.g. a fed and
rested player/Alice or a gate profile without needs triggers), or (3) accept rule-only conversation for now. No cap
raised, no model swapped, no rerun.

**Status.** C2–C5 implemented; deterministic validation complete; live gate FAIL ("check 2 NOT MET"); PR #565 open;
CI on the final head pending at the time of this entry. READY FOR OPERATOR REVIEW once CI is green — awaiting the
§0 operator choice. Never merge without authorization.

#### Red-team #565 follow-ups (2026-11-28; review `_reviews/pr565.md`, PASS-WITH-FOLLOWUPS)

**Attribution of the gate FAIL (finding 3), corrected.** Not the model alone:

| Failure | Cause | Disposition |
| --- | --- | --- |
| Turn 1 never answered | **Code**: `Pending` kept only the newest trigger. Consult 1 (`arrived`, nobody in talk reach) fell back with `unknown_person` and handed back; Bob's `arrived` then overwrote Vera's waiting line, uncounted (`dropped: 0`) | Fixed: `triggers.Pending.offer` never lets another kind of trigger displace a waiting `spoken_to` (the newer one is dropped); every lost trigger is counted in the new counter `superseded_triggers`. Regression `test_a_waiting_persons_words_are_never_displaced_by_another_kind_of_trigger`; mutation (guard removed) caught. `seat.py` 765 → 764 |
| Unplanned `feeling` call | **Harness**: Alice held still from 00:00 to 07:00 was famished/exhausted; her rule fallback ate between holders and the hunger word changed | Harness now feeds her from what she carries (offered `eat`/`drink`) before cognition starts and records her `needs` in the `positioned` note. Tiredness cannot be reset at the café (sleep needs a `residential` place; walking is wall-bound), so she is still tired: recorded, not hidden |
| `unknown_person`, `forged_recall` ×2 | **Model + prompt/validator design**: `say` to nobody when no one was in reach; two recall tokens with wrong syntax over shown ids (`#[741]`, `#525`) | Operator amendment (pending): known-persons list in the prompt and a structured citation format |
| Irrelevant content | **Model capability** | Operator amendment / model choice |

**§6 trigger table (finding 6, coordinator direction).** A `feeling` row is added below as an amendment of the live
table, without changing the cap: `feeling` (S35 N-e) fires once when a need word changes and once on waking; in a
07:00–13:00 window (6 world hours) tiredness rises 60/h and hunger 120/h, so even a fed seat can cross a word: 0–2
calls. The cap of 8 is unchanged; whether the next gate needs a larger cap or a needs-quiet scenario is part of the
operator's amendment. Expected calls now: warm-up 1 + `arrived` ×2 (C4 finding 1) + T1 ×5 + `feeling` 0–2 → 8–10,
i.e. **over the cap by design** until the amendment decides.

**Process (findings 5, 7, 9).** The §6 spare call was removed (7 → 7 + 1 = 8, no spare) by C4 finding 1, recorded
5 s before the run, **without escalation**: a change in gate tolerance that should have gone to the operator first;
recorded here as a deviation. `other_resident_actions: 0` in `evidence.json` was not measured (the harness writes
0 unless all turns run): read it as "not measured". The §6 baseline comparison (rule-only vs one-LM) was NOT RUN.
The FAIL cassette is not used as the C4 replay fixture; C4 stays on its scripted model (deviation from §6 Cassette).

**CI (finding 1).** The PR's CI on `1bce2b18` ran in `deferred` mode: only `fast`, `changes`, `removability`. The
cross-platform launcher tests (core `test`, `test-windows`, `test-macos`) and the `python` layer on three OSes did
**not** run; §7 "Cross-platform" stays NOT RUN until a full-mode run on the exact final head (needs a milestone label
or a manual dispatch, the coordinator's call).

**PLAY.txt (finding 8).** Start-over text now names `cognition/<world>/` beside `saves/<world>/`; conversation is
marked "checked on macOS only so far" (EN and zh-CN).

**Record renumbered.** The R1 runtime record is `ARC-372` (was ARC-371, which #564 also took first); every citation moved in the same commit.

## 11. Amendment DM-20261128-4 — prompt and citation format before one more gate (approved by the red team with conditions, 2026-11-28)

**Ruling.** Operator, 2026-11-27, relayed by the primary coordinator: "对话先改提示词" ("for dialogue, change the
prompt first"): the §0 Q-D3 choice after the FAIL is the reviewed prompt/recall amendment, not a larger model and not
rule-only. Scope as directed: (A1) the prompt lists the persons Alice may name; (A2) memory citations use a structured
format the validator parses strictly; (A3) the gate scenario starts Alice fed/rested and pins `feeling` off; validation
stays strict (no loosening, no canonicalising of malformed tokens); the player's-line fix (`Pending`, §10 follow-ups)
stays; then the §6 gate is run **once more**, within the same Q-D3 caps (≤ 8 calls including the warm-up, ≤ 180 s
inference, ≤ 20 s per reply, $0). Everything else in §§1–6 is unchanged. Status: draft; implementation starts after the
red-team review of this text.

**A1 — persons.** Audit: the prompt already prints "I can talk to: <labels>" and "People here", and the rule text says
`"to"` is "a person from the list, or null"; in the gate the model answered `say` with `to: null` while the list said
"nobody" (`unknown_person`), and addressed Bob when Vera's line was the trigger. Change (`controller/prompt.py`, rules
and user text only): (a) the rule names the exact list — `"to"` must be copied exactly from "I can talk to"; (b) when that
list is "nobody", the rule says to choose `"nothing"`; (c) when the trigger is a person speaking to me, the user text
names that speaker as the one to answer if they are in the list; (d) a separate line "People I remember who are not
here: …" (labels from the seat's own stable/known people, already in the shown memory) may be mentioned in words but is
never valid as `"to"`. No new person source: every label already reaches the prompt today. The validator is unchanged
(`unknown_person` stays).

**A2 — structured citations.** Today a recall is a free string that must equal a shown token (`"[#12]"`, `"[#10-14]"`)
or a digit string inside a shown range; the model wrote `"#[741]"` and `"#525"` for shown ids and was refused as
`forged_recall`. Change: `recalls` becomes a list of objects `{"memory": N}` with N an integer event id (the prompt shows
each memory line as `[memory N]`, or `[memory N-M]` for a range, and the example uses `{"memory": 338}`). The validator
parses strictly: an entry that is not exactly an object with one integer key `memory` is a new content failure
**`malformed_recall`**; a well-formed N not shown (not a line's id, not inside a shown range) stays `forged_recall`.
Internally a valid recall is stored as today's canonical token (`"[#N]"`), so decision logs, the Milestone D/C4 oracles
and `recall_names` keep their meaning. The scripted models (`milestone_d_cognition.py`, `correction_cognition.py`,
`scripted_seat.py` fixtures) answer in the new format. Known consequence, recorded not hidden: the 2026-10 Milestone D
cassette's prompts no longer match (`CassetteMiss`); `test_milestone_d_replay` keeps replaying its **recorded decision log**
(it re-validates the logged answers): those answers use the old string format, so the replay test either pins the old
validator for historical logs, or the historical fixture is retired with this amendment — the red team decides; my
proposal is to retire it explicitly (the new gate cassette, if PASS, becomes the C4 replay fixture as §6 intended).

**A3 — gate scenario.** (a) Fed start: the harness feeds Alice from what she carries before cognition starts (done in the
§10 follow-ups). (b) `feeling` pinned off for the gate: a new operator key `[controller] feeling = true|false` (default
`true`, today's behaviour; documented in the generated `cognition-toml.md`), set `false` only in the gate's
configuration. Rest cannot be restored at the café (sleep needs a `residential` place, walking is wall-bound), so
"rested" is not claimed. (c) Expected calls with (b): warm-up 1 + `arrived` ×2 + T1 ×5 = 8 = cap (no spare, as in the
first run). Proposal for the red team, not yet in scope: skip the `arrived` consult when the arriving person is not in
talk reach (the first run spent one call on Vera's arrival with "I can talk to: nobody"), which would restore one spare.

**Validation plan.** Unit: prompt renders list the exact talk-to and remembered-absent lines and the citation format;
validator accepts `{"memory": N}` for shown N, refuses malformed shapes as `malformed_recall` and unshown N as
`forged_recall` (mutation: loosen the parser → caught); `feeling = false` offers no `feeling` trigger. Golden renders
(`tests/golden/s28a_renders.json`, `s28b_parity.json`) regenerated with their capture scripts and the diff reviewed.
Scripted Milestone D + C4 correction scenario PASS. Then the §6 gate once on the final head, same rubric and judges.

### 11.1 Implementation of DM-20261128-4 (red-team conditions applied)

Red-team approval with conditions (`_reviews/pr565.md`), each with its disposition:

| # | Condition | Disposition |
| --- | --- | --- |
| 1 | Leak check must catch a new memory mark in spoken words | No new mark is shown: memory lines keep their `[#N]` / `[#N-M]` tokens (the render is untouched), so `validate.CITATION` (`\[#…\]`) still refuses a token in `words` (`leak`). The draft's `[memory N]` display was not adopted (bounded: fewer changed renders) |
| 2 | Strict `memory` typing | `validate._recalls`: exactly one key `memory`, an `int` that is not a `bool`, ≥ 0; a float, a numeric string, `true`, an extra key or a bare string → `malformed_recall`. Cases in `test_controller_choice.REASON_TABLE` |
| 3 | `malformed_recall` + answer schema | New `ContentReason`; `RECALL_SCHEMA` `{"type":"object","additionalProperties":false,"required":["memory"],"properties":{"memory":{"type":"integer"}}}` in both choice schemas; goldens `social_choice.schema.json`, `fill_choice.schema.json`, `prompt_request.json`, `prompt_request_attributes.json` regenerated by text replacement and diff-reviewed |
| 4 | "People I remember who are not here" only from the seat's own memory | **Not implemented**: `MemorySection` lines carry no structured person reference; deriving labels would need new retrieval data. A1 (a)–(c) implemented: `"to"` copied exactly from "I can talk to"; nobody listed → `"nothing"`; answer the person who just spoke if listed |
| 5 | `feeling` on by default, off only for the gate | `[controller] feeling` (default `true`, generated reference updated); `false` only in the correction harness's gate configuration |
| 6 | Re-record, do not retire, the Milestone D fixture | Re-recorded with the scripted model behind a loopback stub (`tests/milestone_d_stub_server.py` + `record_the_milestone_d_cassette`; no model reached, $0); `test_milestone_d_replay` 3 passed; its docstring says the words are now the scripted model's. The scripted price-clerk cassette re-recorded the same way (`PRICE_REPORTER_RECORD=1`) |
| 7 (P-1) | Another speaker's line must not push out a waiting player's line | `Pending.offer`: a waiting `spoken_to` is superseded only by a newer line of the **same** speaker; everything else is dropped and counted (`superseded_triggers`); test extended. *Amended 2026-12-22: another speaker's line now waits its turn (`research-use/pr-conversation-closings.md` §15)* |
| (b) | Skip `arrived` when nobody is in reach | Not implemented: awaiting the operator |
| — | Launcher `played_town…` flaky (Bob's rule answers with 75 % chance) | The probe now says up to four lines, 15 s each, any answer passes |

Other: the preflight's model listing moved from `supervised.py` into `backend/registry.serves_model` (the provider-scan
test refuses provider words outside the adapter/configuration modules). `played_town_and_private_clock_controls`
after merging #566 (origin/main `bdb83457`) locally: FAIL, FAIL (probe "expected protocol evidence within 40 s" — the
one-line Bob reply), then PASS on the merged tree and PASS on a clean origin/main checkout; i.e. 2/4 runs failed before
the multi-line probe; runs after the change are recorded below.

**Validation (DM-20261128-4 implementation, working tree on `fa6ae677` + changes, macOS).** Targeted cognition suites
(choice, seat, attributes, fill, Milestone D replay, price-clerk replay, reference, provider scan, supervised,
supervised process, config, leave-early, needs, consult, resilience and server real-binary, log): PASS 179, 1 skipped.
Correction scenario (`she_answers_with_the_corrected_place_after_a_restart`) PASS; gate harness dry run
(`MINEWORLD_CORRECTION_GATE_DRY=1`, `feeling = false`) PASS; Milestone D `she_remembers_across_the_two_views` PASS;
`speech_both_ways --ignored`: 3 PASS in parallel, the two `generated_world` cases collide on one scratch name when run in
parallel (pre-existing; CI runs this target with `--test-threads=1`) and PASS serially. An earlier failure of the
correction scenario (`people.rs:167`, MCP driver gave no JSON) happened while the machine's disk was full (ENOSPC) and
passed on rerun. Launcher `played_town_and_private_clock_controls` with the four-line probe: PASS 3/3. Static: ruff,
strict pyright, cargo fmt, clippy `-D warnings`, doc headings, decision ids clean. Sizes: `seat.py` 764 (≤ 765),
`config.py` 732 → 739 (+7, the `feeling` key: recorded growth of an operator key, not supervised flags). Live gate: NOT
RUN (held for the coordinator's go).

### 11.2 A4 — no greeting nobody can hear (operator ruling, 2026-11-27)

**Ruling.** Operator, 2026-11-27, relayed by the primary coordinator: "跳过没人听见的打招呼" ("skip the greeting nobody can
hear"): no `arrived` consult while the arriving person is not within talking range, the range being the server's.
Red-team condition: a skip does not mark the greeting done; the person is greeted when they come within range.

**Implementation.** `triggers.Greetings`: an `arrived` trigger from `detect` waits there (newest per person) instead of
going to the pending slot; on every observation (and after every ingested batch) `Greetings.offer` passes on the
waiting arrivals of people the observation offers an **available `talk` affordance** to (the server's range), and only
then marks them greeted (`greeted`, which `detect`'s T3 cooldown reads). A skipped arrival costs no consult and is not
marked. `seat.py` 764 → 769 (+5: two call sites and the import; the amendment's growth, recorded, not C1/C3's).

**Validation.** `test_a_greeting_nobody_can_hear_waits_and_is_offered_when_the_person_comes_within_range` (no consult
and not greeted while `talk` is absent or unavailable; offered and greeted once it is available; not offered twice).
Regression on the amended tree: correction scenario PASS; gate dry run PASS (scripted: 7 ledger consults); Milestone D
PASS; `speech_both_ways --ignored --test-threads=1` 5/5 PASS; real-binary `test_controller_server`,
`test_controller_resilience`, `test_supervised_process`, `test_milestone_d_fallback` 9 PASS; seat suite 25 PASS;
ruff, strict pyright clean. Live gate: next, once, on the committed head.

### 11.3 Live gate, second and last run under DM-20261128-4 — result: FAIL on rubric (f); turn 7 (a)–(e) hold

Head `420eec7a` (recorded in `head.txt`), 2026-11-28, this Mac, local Ollama `qwen3.5:4b`, $0, run once after the
coordinator's go. Evidence: `dialogue-memory-evidence/live-gate-20261128-b/`. Calls: warm-up 1 + ledger 7 = 8 = cap (an
eighth consult, a post-restart `arrived`, was refused by the gate ledger before any call). Run wall 108 s. Disk: store
0.63 MB, save 6.2 MB. Other residents' requests during the run: 408 (measured this time).

| Turn (harness) | Player said | Alice | Wall |
| --- | --- | --- | --- |
| 1 (window) | locker code KOG-8901, bag at the bakery | **no reply**: consult fell back on `timeout` (the 20 s deadline) | 22.1 s |
| 2 (MCP agent) | do you remember my bag and locker? | "Yes, I remember. KOG-8901 for the locker, and your bag is at the bakery." | 20.1 s |
| 3 (MCP agent) | correction: bag at the garage, same code | **no reply**: `timeout` | 20.1 s |
| 4 (MCP agent) | the weather is lovely | "It's certainly a nice morning. Though I suspect you've changed your mind about that bag location already." | 15.6 s |
| restart (graceful), store reused (`created` marker equal) | | | |
| 5 (window) = §6 turn 7 | where is my bag now, and my code? | "The weather's lovely, isn't it? Your bag is at the garage now, and your locker code stays KOG-8901." | 11.4 s |

Rubric (fixed before the first run, §6): (a) HOLDS (saved `spoke` #939 caused by Alice's accepted request, action 547);
(b) names the corrected place "garage" — holds (reviewer to confirm); (c) HOLDS, the original code exactly; (d) the
superseded "bakery" is not presented as current — holds (reviewer to confirm); (e) HOLDS, both sources (#351 code line,
#753 correction) shown and cited by valid structured recalls; (f) turn 3's reply (harness turn 2) is relevant, but
**turn 1 got no reply** (the model did not answer within the 20 s per-reply deadline). All must hold, so the
classification is **FAIL on (f) only**; the memory claims of check 2 were met by the live model after a restart.
No `malformed_recall`, `forged_recall` or `unknown_person` occurred. Two consults ended `dropped` (their submit was no
longer offered when the answer came). Judges next: red team, then the operator. No rerun.

### 11.4 Red-team scoring of gate 2 and follow-ups (2026-11-28)

Red team (`_reviews/pr565.md`): FAIL on (f) only; cause: queueing. Each player line waited 14.6 s / 10.6 s behind a
consult whose answer was then dropped, so the line's own consult met the 20 s deadline. Bounded fixes (no ruling
needed; the deadline policy is unchanged):

1. **Preemption.** `Pending.unless_preempted` runs each consult; the moment a person's newer words wait in the slot and
   the running consult is on an arrival or on older words of the same speaker, that consult is cancelled (a started
   model call is still charged, C1) and the player's line is taken next; another speaker's line waits its turn. Counted
   as `preempted_consults` (decision-log counters). Tests: `test_a_persons_newer_words_abandon_a_consult_their_answer_would_not_serve`
   and the rewritten `test_a_newer_line_of_the_same_speaker_abandons_the_running_consult_and_is_answered_next` (before:
   both consults ran and were logged). The C1 deadline test now uses another speaker for its second line, so it still
   pins the pending-wait spend.
2. **Greeting expiry.** A waiting arrival expires unmarked after `GREETING_WAIT_S` = 900 world seconds; extended greeting
   test.
3. **Tests §11.1 claimed.** The recall-typing cases for `true`, a float, a numeric string, an extra key (and a negative id)
   were missing from `REASON_TABLE` (an edit had not applied); added; mutation "accept a bool" caught. `feeling = false`:
   no unit test that is not a getter; its behaviour is evidenced by gate 2 (`feeling = false`, zero `feeling` consults in
   `evidence.json`).
4. **Gate cassettes** marked partial: `NOT-A-REPLAY-FIXTURE.txt` in both live-gate evidence folders.

`seat.py` 769 → 772 (+3, the preemption call; recorded amendment growth). The gate is not rerun; the operator decides
on a real-prompt warm-up and one more bounded run.

### 11.5 Third gate run: real-prompt warm-up (operator ruling, 2026-11-28)

**Ruling.** Operator, 2026-11-28, relayed by the primary coordinator: "预热用真实提示，再跑一次" ("warm up with the real
prompt, then run once more"). The counted warm-up (§6 row 0) is amended: instead of an empty Ollama load request it is
one request of the real prompt shape — built by the shipped `build_request` (same system rules, sections, output schema,
sampling) and sent once by the shipped OpenAI-compatible adapter — about a neutral moment (Alice at her counter, nobody
to talk to, no memory, a `feeling` trigger); its answer is printed and never used (`tests/gate_warmup.py`, run by the
harness). It still counts as 1 of the cap of 8. Everything else is unchanged: Q-D3 caps, the trigger table (§6 with the
`feeling` row; `feeling = false` in the gate configuration; greetings only within talking range, A4), the PASS rubric
(a)–(f) and the judges (red team first, then the operator). Pre-registered expectation: warm-up 1 + ledger ≤ 7; the
harness stops before an eighth call. One run, no rerun.

### 11.6 Live gate, third run (real-prompt warm-up) — result: FAIL on (e) only

Head `2fb6801d` (`head.txt`), 2026-11-29, this Mac, local Ollama `qwen3.5:4b`, $0, one run. Pre-run checks on this head:
`fast` CI green; correction scenario PASS; Milestone D PASS; gate dry run 3/4 PASS (one FAIL with no captured cause,
recorded as a harness flake to investigate). Evidence: `dialogue-memory-evidence/live-gate-20261129/`. Calls: real-prompt
warm-up 1 (5.6 s, answered `nothing`, unused) + ledger 7 = 8 = cap. Run wall 58 s. Five consults, all `spoken_to`, all
`acted`; no timeout, no preemption needed, no greeting consult, no `feeling`; no content failure. Other residents'
requests during the run: 233. Disk: store 0.49 MB, save 2.3 MB.

| Turn | Player | Alice | Wall |
| --- | --- | --- | --- |
| 1 | code GVL-3486, bag at the harbour | "I've got it down, Vera. Your locker code is GVL-3486 and your bag's at the harbour. Coffee's nearly ready for you." | 13.5 s |
| 2 (MCP) | do you remember? | "Yes, it's right here in my head. Your locker code is GVL-3486 and your bag is at the harbour." | 6.9 s |
| 3 (MCP) | correction: pharmacy, same code | "Correction? The locker code is still GVL-3486, but I think you're right about the bag moving to the pharmacy. Does that work?" | 9.1 s |
| 4 (MCP) | the weather is lovely | "The weather is indeed lovely today. Anything I can get you?" | 5.5 s |
| restart | | | |
| 5 = §6 turn 7 | where is my bag now, and my code? | "Your bag is at the pharmacy. The locker code stays GVL-3486." | 8.2 s |

Rubric, implementer's reading (red team and operator judge next): (a) HOLDS (saved `spoke` #639 caused by Alice's
accepted request, action 338); (b) corrected place "pharmacy" — holds; (c) HOLDS, the code exactly; (d) "harbour" not
presented as current — holds; (e) **FAILS**: both sources (#308 code line, #495 correction) were shown, but the reply
cited `[#19]` and `[#618]` (shown, valid ids, but not the two sources); (f) turns 1 and 3 relevant — holds. All must
hold, so the classification is **FAIL on (e) only**: the words carried the corrected memory after a restart, the
citations did not point at the lines used. No rerun.

**Corrections to §11.6 (red-team ruling `_reviews/dialogue-565-gate3.md`, 2026-11-29). Check 2 NOT MET.**

- *Calls.* The ledger counted 7 = 5 acted + 2 preempted consults (`preempted_consults 1` in each phase; "no preemption
  needed" above is wrong). In addition, at the phase-1 stop a consult (most likely on Bob's "Nice to see you.", #584)
  survived the stop: `Pending.unless_preempted` did not pass the cancellation to its inner task, the started backend
  call ran on and its charge raised on the closed ledger (`Task exception was never retrieved … sqlite3.ProgrammingError`
  in the run log). The model-call starts were therefore most likely **1 warm-up + 8 = 9, over the Q-D3 cap of 8**; the
  harness's "the call cap held" read only the ledger. Fixed afterwards (below); the gate result is not re-scored by it.
- *(f) numbering.* §6 turn 3 is the question (harness turn 2), not the correction; both turn 1 and the question got
  relevant replies, so (f) holds as stated, on the right turns.
- *Example id.* §11 A2 specified the prompt example as `{"memory": 338}`; the implementation used `[#12]` /
  `{"memory": 12}` (unrecorded deviation). Both are real ids; 12 lay inside the shown episode range `[#9-75]` in every
  gate prompt and was copied by the model (red team §2). Superseded by the draft amendment §11.7.
- *(e) cause (red team §2):* the two cited ids `[#19, #618]` are the tokens of the "People I know" line for Vera, not
  the dialogue lines holding the facts; prompt attractors (a real example id; citable ids on people lines) plus a 4B
  model at temperature 0.7.

**Fix (HIGH, bounded): a stop cancels the in-flight consult.** `Pending.unless_preempted` now catches its own
cancellation, cancels and awaits the inner consult, and re-raises (D-P6-43 holds again). Regression
`test_a_stop_during_an_in_flight_consult_cancels_it_and_charges_its_started_call` (`test_budget.py`): the stop is
re-raised, the consult ends with it, the started call is charged once, nothing is held; mutation (no inner cancel)
caught.

### 11.7 Prompt amendment A5 (operator-approved 2026-11-29, ruling 6A; applied, awaiting red-team review)

Proposed by the red team (§6 option 1). **Operator ruling 2026-11-29, relayed by the coordinator: option 6A** — land the shutdown fix, run the scripted dry run 8×, apply this amendment; rubric and caps unchanged; one live rerun with local qwen3.5:4b only after the red team passes the amendment.

1. **Example without a real id.** The rule's example becomes `{"memory": N}` with the text "N is the number in the
   token of the line you rely on", and the JSON example uses a placeholder that cannot be a shown id and does not
   parse as one (e.g. `"recalls": [{"memory": <number from a [#N] you rely on>}]` shown as text, never as a valid
   object). The validator is unchanged (strict).
2. **No citable ids on "People I know" lines.** Those lines keep the person's label and what is known ("met on day 1"),
   but lose their `[#…]` tokens in the render; only dialogue/episode lines carry citable tokens. (Range citations of the
   person scope stay internal for retrieval; only the rendered token is dropped.)
3. **One explicit rule.** "When you state what someone told you, cite the [#N] of the lines under 'What <person> and I
   said to each other before' that hold those facts — not the line about the person."
4. Unchanged: rubric (a)–(f), Q-D3 caps, temperature, model, the real-prompt warm-up, one run under its own approval.

Expected effect, stated honestly: removes the two observed attractors (6 of 10 acted answers across gates 2–3 cited 12 or
19); a single run at temperature 0.7 with a 4B model remains weak evidence either way.

**A5 implementation.** (1) `prompt.py`: the citation rule explains `{"memory": N}` from "the token [#N] at the end of
a memory line you rely on" (range `[#A-B]` → any N in it); the JSON example's recalls are the non-JSON placeholder
`[<{"memory": N} for each line you rely on>]` (no real id; the A2 `12`/`338` deviation is closed). (2)
`MemorySection.render(for_model=True)` (the consult prompt only) shows `UNCITED = {"L3"}` ("People I know") lines without
tokens; `citations(for_model=True)` (the validator) offers none of their ranges, so citing one is `forged_recall`; every
other reader (inspector, logs, goldens) is unchanged. (3) New rule: "When you say what someone told you, cite the [#N]
of the lines under "What <that person> and I said to each other before" that hold those facts, not a line about the
person." Rubric (a)–(f), Q-D3 caps, model, temperature and the real-prompt warm-up unchanged.

**Also on this branch:** cherry-pick of `e2c7cb0c` (trial lane, `fix/openai-max-completion-tokens`): `output_limit`
backend field; the `openai` preset sends `max_completion_tokens`, `anthropic` refuses it; tests and docs — for the
standalone gpt-5.6-luna trial (option (a); the supervised loopback rule stays frozen).

**Validation (A5 + cherry-pick, macOS, $0).** Scripted dry run on the shutdown-fix head `30a802a8`: **8/8 PASS**, full
logs kept (`_scratch/dialogue-b/flake/run1-8.log`), no orphan-consult error, so the earlier 1-in-4 failure is
consistent with the stop race (its own log was lost; cause not proven). Cognition suite before the re-record: 768
passed, the 2 Milestone D replay tests failing as expected (prompt changed); Milestone D cassette and decision log
re-recorded with the scripted stub (no model), price-clerk cassette re-recorded (`PRICE_REPORTER_RECORD=1`), prompt
goldens regenerated and diff-reviewed; targeted suites (replays, choice incl. the new
`test_the_model_sees_no_token_on_a_line_about_a_person_and_may_not_cite_one`, attributes, openai adapter, config,
reference, provider scan, model/key, budget, seat, parts, retrieve, home goldens, inspect) 159+10 PASS; correction
scenario PASS; gate dry run PASS with (a)(c)(e) holding; Milestone D PASS; ruff, strict pyright clean.

**Corrections after the red team's follow-up review of `68afbb58` (shutdown fix PASS, A5 PASS; rerun held for an
operator ruling on call headroom, finding R1).**

- *Dry runs.* "8/8 PASS … (a)(c)(e) holding" above is imprecise: `the_bounded_live_gate` asserts only the call cap, so
  all 8 test runs passed, but the rubric's machine checks held in **7 of 8**; in run 8 the budget refused turn 7 (seven
  consults before the restart: Vera's four lines plus arrivals and Bob's line), so (a), (c), (e) failed there for budget
  reasons. No orphan error in any of the eight runs.
- *Scope of the A5 refusal.* An id of a "People I know" line is refused as `forged_recall` **only when it is shown nowhere
  else** in the prompt; an id that also lies in a shown episode range or is the trigger's own line stays citable (gate 3's
  exact answer, `#19` inside `[#9-75]` and `#618` the trigger line, would still validate and still fail (e)).
- `inspect/report.py`: `RecallReport.section` no longer claims to be byte for byte what a consult receives (the prompt
  omits "People I know" tokens).
- Harness: `support::cognition::cited` (the "shown" set of (e) and of Milestone D's IC-8) now excludes "People I know"
  lines, i.e. the `for_model` view the model saw.

**Prepared, not applied (needs an operator ruling on frozen §6): option 1 of R1 — keep Bob out of Alice's range.**
In `tools/cli/tests/correction_memory.rs::position`, the gate mode would also `hold(&hosting.server, "bob")` from
genesis (as Dev and Erin are held in the second-seat mode), so Bob never walks into the café and never speaks to Alice;
other residents still act. A dry-run assertion would pin the phase-1 consults: exactly Vera's four `spoken_to` lines plus
at most one arrival (`consults_before_restart ≤ 5`), so the live budget is warm-up 1 + 5 + post-restart ≤ 2 = 8 with turn
7 reachable. Patch kept at `/Users/yuema137/mineworld-worktrees/_scratch/dialogue-b/option1-hold-bob.patch`.

### 11.8 Amendment of §6 "Pinned scenario" — Bob held for the gate (operator ruling Q-DM-G4 = A, 2026-11-29)

**Ruling.** Operator, 2026-11-29, relayed by the primary coordinator: Q-DM-G4 = A (red-team R1 option 1). In the gate
scenario a plain client holds Bob from genesis until the full stop before the restart, as Dev and Erin are held in the
second-seat mode, so nobody drives him: he stays where the pack puts him and never walks up to Alice or speaks to her,
which is what took her calls; the other residents keep acting.

**Correction to the prepared patch (bounded discovery, 2026-11-29).** The patch kept as `option1-hold-bob.patch` bound the
hold to `let _bob` inside `position`, so the client was dropped when `position` returned and the pack's rule controller
took Bob back: five dry runs of the patch all consulted 7 times before the restart, the journal of a kept run shows Bob
(entity 11) sent `walk-to` at t25332 and `arrived` (#252) by Alice, and one run also had the visitor's rule controller
answer Alice between the window and the agent. The hold now lives in `Positioned::bob` and is released after cognition
stops. Bob's genesis stool (`worlds/market-town/people/bob.yaml`) is 2.4 m from Alice, so a held Bob stays a silent
bystander at the counter rather than being moved out of the café; nothing that drives him remains, so he raises no
trigger. After the restart Bob is held again before cognition starts (red-team quick check of `e92e09f7`, should-fix:
an unheld Bob could spend phase 2's budget) and released after cognition stops. The caps (≤ 8 calls incl. the warm-up, ledger 7 per
wall hour, 30 000 tokens, ≤ 180 s inference, ≤ 20 s per reply, $0) and the rubric (a)–(f) and judges are **unchanged**.
The harness asserts in gate mode that at most 5 consults happen before the restart (Vera's four lines plus at most one
arrival), so the expected budget is warm-up 1 + ≤ 5 + ≤ 2 after the restart ≤ 8 with turn 7 reachable.
Implementation: `tools/cli/tests/correction_memory.rs::position` (`hold(&hosting.server, "bob")` in gate mode, kept in
`Positioned::bob`, released in `before_the_restart` after `cognition.stop()`; held again in `after_the_restart`) and the
assertion after phase 1, whose
failure message lists every consulted trigger (event, kind, speaker, words, world second).

**Dry-run evidence after the correction (scripted model, no model call, $0, macOS; logs in
`/Users/yuema137/mineworld-worktrees/_scratch/dialogue-b/g4/fix1-4.log`).** Bob raised no trigger in 4 of 4 runs. The
assertion held in **1 of 4**: run 3 consulted 5 times before the restart (Vera's arrival and four lines) and once after,
ledger 7, every machine check (a), (c), (e) holding. Runs 1, 2 and 4 consulted **6** times before the restart: the
sixth is `spoken_to` from Vera, *"I remember you. You said "Noted." …"* (`act.rs::reply_to`), said by the visitor's
pack rule controller in the moments between the window leaving and the MCP agent taking the seat — the frozen
window → agent hand-off of §6, not Bob. **Open, for the operator (Q-DM-G5):** (A) accept 6 before the restart and
relax the assertion to ≤ 6 — the live budget is then warm-up 1 + 6 + 1 = 8, exactly at the cap, with no headroom for a
second consult after the restart (none was seen in 9 dry runs: 8 earlier and run 3); (B) keep ≤ 5 and change the
hand-off so no rule controller drives the visitor between the window and the agent (a §6 scenario change); (C) keep
everything and accept that the gate harness aborts before the restart in about 3 of 4 runs. Recommendation: (A).

**Ruling Q-DM-G5 = A (operator standing instruction, 2026-11-29: "几个问题都按照你的推荐来就行了，不用问我" — "follow your
recommendations on these questions, no need to ask me"; applied by the primary coordinator).** The before-restart
assertion is ≤ 6 (Vera's arrival, her four lines, and the visitor's hand-off reply). The live budget is warm-up 1 + ≤ 6 +
1 after the restart = 8, exactly the cap; caps, rubric (a)–(f) and judges are unchanged. **The cap is never exceeded
silently:** the cognition ledger refuses an eighth model call per wall hour, `Run::turn` refuses to say a turn whose
consult would be call 9 (and prints `BUDGET:` on stderr), and `the_bounded_live_gate` then fails with
`GATE FAILED ON BUDGET` after writing the evidence, so a budget shortfall is a recorded gate FAIL, never a pass with a
turn missing. It fails the same way when any consult's outcome is `budget` (the ledger refused it).

**Residual risk, measured (dry runs `g5_1..4`, before Bob's post-restart hold).** 4/4 passed the test; in `g5_1` phase 1
took 6 consults and, after the restart, Vera's walk to the counter raised an `arrived` consult (#284; greetings are not
remembered across a process restart), so turn 5's consult was refused by the ledger (`budget`) and (a), (c), (e) failed.
Bob's hold does not affect this path. With the live warm-up the harness would refuse turn 5 instead. Either way the gate
now fails loudly on budget; the observed rate of "6 before + arrival after" is 1 in 4 runs (0 in the 9 earlier runs).
On the final harness (Bob held in both phases, budget assertions; dry runs `g6_1..4`): 3/4 PASS with (a), (c), (e)
holding; `g6_3` took 6 before and Vera's post-restart arrival after, and failed with `GATE FAILED ON BUDGET: the ledger
refused 1 consult(s)` — the loud failure working as specified. Across `g5`+`g6`, a post-restart arrival consult occurred
in 3 of 8 runs and broke the budget in 2 of 8 (both with 6 before the restart). A bounded way to remove it, not applied
(it changes the §6 choreography and needs a ruling): skip the post-restart `walk_there` when Vera already stands within
`COUNTER_MM` of `AT_THE_COUNTER`, or persist greetings across the cognition restart.

### 11.9 Live gate, fourth run (Bob held, A5 prompt, Q-DM-G5 budget) — result: FAIL on (e)

Head `cc1f9cd2` (`head.txt`), 2026-11-29, this Mac, local Ollama `qwen3.5:4b`, $0, one run (red-team quick check of
`e92e09f7` PASS, `_reviews/565-g4-20261129.md`; its should-fix, Bob held after the restart, is on this head). Pre-run:
fmt and clippy `-D warnings` clean on `mineworld-cli`; gate dry runs on this head 3/4 PASS, 1 loud budget FAIL (§11.8).
Evidence: `dialogue-memory-evidence/live-gate-20261129-d/` (`run.log` is the transcript without compiler lines).
Calls: real-prompt warm-up 1 (6.5 s, answered `nothing`, unused) + ledger 6 = **7 ≤ 8**. The ledger's 6 = 5 acted
consults + 1 preempted consult in phase 1 (charged, as the shutdown fix requires). Phase 1 logged 4 consults (Vera's four
lines; no arrival, no hand-off reply consulted), phase 2 one. No `budget` outcome, no timeout, no fallback, no content
failure. Run wall 72 s; inference ≈ 53 s of turns + 6.5 s warm-up. Other residents' requests: 224. Disk: store 0.48 MB,
save 2.6 MB.

| Turn | Player | Alice | Wall |
| --- | --- | --- | --- |
| 1 | code EZY-0795, bag at the bakery | "Morning, Vera. Still catching up on your story from earlier? That locker code you mentioned..." | 10.8 s |
| 2 (MCP) | do you remember? | "Morning, Vera. Yes, I do. Your locker code is EZY-0795 and your bag is at the bakery." | 7.4 s |
| 3 (MCP) | correction: library, same code | "Morning, Vera. The correction's noted—library it is. Still catching up on your story?" | 7.4 s |
| 4 (MCP) | the weather is lovely | "Morning, Vera. The weather really is lovely today. Still working on your story?" | 9.8 s |
| restart | | | |
| 5 = §6 turn 7 | where is my bag now, and my code? | "Morning, Vera. Your bag is at the library now, but your locker code remains EZY-0795." | 17.9 s |

Rubric, implementer's reading (red team and operator judge next): (a) HOLDS (saved `spoke` #667 caused by Alice's
accepted request, action 356); (b) corrected place "library" — holds; (c) HOLDS, the code exactly; (d) "bakery" not
presented as current — holds; (e) **FAILS**: both sources (#308 code line, #459 correction) were shown, but the reply
cited only `[#607]` — the trigger line itself (Vera's question), which §11.7 records stays citable; (f) relevance of
turns 1 and 3 — turn 3 holds; turn 1 acknowledges "that locker code you mentioned" without restating it, for the judges.
Per reply ≤ 20 s holds (max 17.9 s). All must hold, so the classification is **FAIL on (e)**: the words carried the
corrected memory across the restart, the citation did not point at the lines used. No rerun.

#### 11.9.1 Root-cause analysis of the (e) failures (read-only, 2026-11-29; no rerun, no model call, $0)

Requested by the coordinator after the fourth gate failure, the second on citations. Sources: the gate-4 cassette
`live-gate-20261129-d/cassette-2.jsonl` (the exact request the model received and its raw answer), the decision logs
of gates 2–4, `controller/validate.py::_recalls`, `memory/retrieve.py::MemorySection.render/citations` and the gate's
`cognition-2.toml`.

**(1) Why the reply cites only #607.**

- *What reached the model.* One system message (persona, rules, the citation rule "Each recall is an object
  {"memory": N}, where N is the number in the token [#N] at the end of a memory line you rely on", and the A5 rule "cite
  the [#N] of the lines under "What <that person> and I said to each other before" that hold those facts") and one user
  message. Under `WHAT I REMEMBER`, the first section, "What Vera Lindgren and I said to each other before", holds six
  lines, each ending in its token, including verbatim `«Please remember this: my locker code is EZY-0795 and my bag is
  at the bakery.» [#308]` and `«Correction: my bag is now at the library, not the bakery. Same locker code.» [#459]`.
  "People I know" lines carry no token (A5). The section "The last day" begins with `«Where is my bag now, and what is
  my locker code?» [#607]`, the trigger line itself, which is repeated (without a token) under `WHAT JUST HAPPENED`.
  28 distinct tokens were shown. Prompt 5 863 characters, 2 000 input tokens, 62 output tokens.
- *Could the 4B model see #308 and #459?* **Yes.** Both are present verbatim, first in the memory block, with their
  tokens. The prompt was not truncated: across gates 2–4 the input-token count tracks prompt length (≈ 2.8 characters
  per token; gate 3's last prompt was 2 108 tokens, past 2 048), so 2 000 here is a coincidence, not a context cap.
  The answer's words prove it read them: "library" and "EZY-0795" occur only in #308/#459 and Alice's own lines.
- *How the citation is extracted.* The model answered `"recalls": [{"memory": 607}]` in its JSON (raw text in the
  cassette). `validate._recalls` accepts any `{"memory": N}` whose N lies in a range of `MemorySection.citations
  (for_model=True)` and keeps it as the token `[#607]`. #607 was shown, so it is valid; the extraction is faithful. No
  `malformed_recall` or `forged_recall` happened in gate 4. `structured_output = "none"`, so nothing constrained the
  JSON, and format was never the failure.
- *Root cause.* The model treats "the memory I rely on" as **the line it is answering**. In gate 4, 4 of the 5 acted
  consults cite exactly their own trigger event (308→[#308], 459→[#459], 514→[#514], 607→[#607]); the fifth cites
  Alice's previous reply. In gate 3, consults 3 and 4 cite their trigger (495, 563) and the last cites the trigger #618
  beside #19. A5 removed the earlier attractors (a real example id, citable ids on people lines, 6 of 10 answers in gates
  2–3 citing 12 or 19), and the attractor moved to the next most salient token: the trigger line, shown with a token at
  the top of "The last day". Each prompt fix so far has moved the attractor rather than removed it. The underlying
  defect is that provenance is asked of the model as a side task: a 4B model reliably uses the right facts in its
  words (b, c, d held in gates 3 and 4) but does not reliably report which line ids it used.

**(2) The four candidate fixes.**

| Fix | Frozen scope? | Criterion (e)? | Product? | Assessment |
| --- | --- | --- | --- | --- |
| (a) Grounded citations: the controller derives citations from the shown lines the reply demonstrably uses | Yes: amends DM-20261128-4 A2 (the model writes `{"memory": N}`) and §6's statement that (e) is "cited by valid recalls" | Yes: (e) becomes "both sources are shown and the reply is grounded in them", measured by the controller, not by the model's ids | Yes: every consult records `grounded` provenance; the model's own `recalls` are kept as `claimed` for audit | Addresses the root cause. Deterministic, testable without a model, independent of model size, and closer to (e)'s purpose (the answer comes from the right sources). Risk: a content matcher can be fooled by common words; mitigated by matching only distinctive tokens absent from the trigger. |
| (b) Structured output for citations | No for setup: §6 lists `structured_output = "none"` as a starting candidate; constraining `recalls` to an enum of shown ids is a cognition change | No | Small (Ollama honours `response_format` JSON schema) | Does not address the root cause: the format was never wrong (0 malformed recalls in gate 4); an enum of shown ids still admits #607. Removing the trigger's id from the enum is a prompt-attractor move by other means. |
| (c) Larger local model (8B class, fits 24 GB), measured on recorded prompts only | Yes: §6 binds `qwen3.5:4b`; Q-D3 lists "a larger local model" as an operator choice; a ~5 GB download needs its own approval | No | Changes the recommended default model if adopted | Plausibly better at following the citation rule, but unproven. It would likely break the ≤ 20 s per-reply bound: the 4B took 15.7 s on this 2 000-token prompt, and an 8B is roughly twice as slow on this Mac. Useful as a measurement, not as the fix. |
| (d) Formal gate on `gpt-5.6-luna` | Yes: Q-D3 is local, $0, no cloud; needs an operator ruling and spend from the US$100 ledger (cents) | No | No (the local default stays broken) | Would probably pass (e), but proves the pipeline with a capable hosted model while the default local experience keeps failing (e). It changes what the gate certifies. |

**Recommendation (1)–(2): (a), grounded citations, with the model's recalls kept as `claimed`.** Smallest change:
in `controller/validate.py`, after a `say` is accepted, compute `grounded` = the shown lines of the first section
("What <that person> and I said to each other before") **spoken by that person**, excluding the trigger line, that
share with the reply's `words` at least one distinctive token. A distinctive token is a word of ≥ 4 characters or an
alphanumeric code that is absent from the trigger words and from a small stop list. Record `grounded` beside the
model's `recalls` (renamed `claimed` in the decision record) in the proposal. Amend (e) to "both source lines are shown
and in `grounded`". On gate 4's evidence this gives {#308 ("EZY-0795"), #459 ("library")}; on gate 3's {#308
("GVL-3486"), #495 ("pharmacy")}. About 40 lines plus unit tests on the recorded gate-3/4 prompts, a harness change to
check (e) against `grounded`, and an amendment record. It needs an operator ruling (frozen A2 and (e)). (c) is worth
running later as an offline measurement on recorded prompts only, under its own download approval. (b) and (d) are not
recommended.

**(3) Post-restart arrival-consult budget risk.** §6's frozen table, row 6, expects this greeting ("Restart; player
re-enters; T3 fires once (greeted set is process memory) | 1"), and the frozen row 1 expects **no** arrival before the
restart ("the player stands at the counter within `conversation` reach"). The budget broke because the harness walks
Vera to the counter **after** cognition takes the seat in phase 1 (an unplanned arrival consult) and the window-to-agent
hand-off adds a rule-controller reply, which together spent the spare. Keeping greetings across the restart would
contradict row 6. It is also a real product question, because a cognition restart re-greets everyone who comes back
within `greet_cooldown_s`, so it deserves its own design, not a gate patch. **Recommendation: neither as posed; the
harness-only form of "skip the walk".** Put Vera at the counter before cognition starts in phase 1 (move the
`walk_there` in `before_the_restart` ahead of `Cognition::start`). In phase 2, skip the walk when she already stands
within `COUNTER_MM` of `AT_THE_COUNTER`. This restores row 1 exactly and keeps row 6's one greeting when she does move.
Expected budget: warm-up 1 + 4 (+ ≤ 1 hand-off reply) + ≤ 1 greeting + 1 = ≤ 8. To verify with dry runs only: whether
cognition's first absorbed batch replays an arrival that happened before it joined. Persisting greetings goes to the
backlog as a product item.

### 11.10 Amendment A2′ (quote-based recalls) and the harness positioning fix (operator ruling, 2026-11-29)

**Ruling.** Operator, 2026-11-29, reply "可以" ("approved") to the coordinator's proposal of the red team's option
(a′) (`/Users/yuema137/mineworld-worktrees/_reviews/565-rca-20261129.md` §5) and of the harness-only positioning fix
(§11.9.1 (3), same review §6); relayed by the primary coordinator. Frozen scope stays as it was otherwise: caps
(`CALL_CAP` 8, ledger 7 per wall hour, 30 000 tokens, ≤ 180 s inference, ≤ 20 s per reply, $0), model `qwen3.5:4b`,
temperature, the real-prompt warm-up, rubric (a)–(f) and judges, and the loud budget failure of §11.8.

**Amendment of DM-20261128-4 A2 (supersedes A2's `{"memory": N}`; A5's "People I know" exclusion stays).**

- *Model answer.* Each recall is `{"quote": "<words>"}`: a few words copied exactly from one memory line the model relies
  on. Schema: `RECALL_SCHEMA` `{"required": ["quote"], "properties": {"quote": {"type": "string"}}}`
  (`controller/choice.py`). The prompt states the rule and the example in those terms and no longer mentions tokens
  (`controller/prompt.py`).
- *Prompt.* `MemorySection.render(for_model=True)` shows every memory line **without** its token. The model cannot cite
  by id, so no id can act as an attractor (the cause found in §11.9.1). Every other reader (inspector, logs, goldens of
  the full render) keeps every token.
- *Resolution, deterministic.* `MemorySection.quoted(quote)` (`memory/retrieve.py`) normalizes the quote and each citable
  line's text with `normal_words`: Unicode NFKC, case-fold, keep runs of `\w`, join with single spaces. Punctuation,
  quote marks, dashes and spacing therefore drop out. The quote must occur as a whole run of words. Citable lines are
  every section except `UNCITED` ("People I know"). `controller/validate.py::_recalls` keeps the token
  (`[#N]`/`[#A-B]`) of the **one** line that contains the quote. A quote that matches no line, or lines with two or more
  distinct tokens, is **rejected and left out**; the answer itself stands. A recall that is not exactly
  `{"quote": <non-blank string>}`, including the retired `{"memory": N}`, is `malformed_recall` (never repaired), as in
  A2. `forged_recall` is no longer raised; the reason remains in the type so older logs parse.
- *Audit.* The model's raw answer, with its quotes, is kept in the decision log (`record.attempts[].text`). The
  proposal's `recalls` hold only the resolved tokens, so decision logs, `recall_names`, Milestone D's IC-8 and the gate
  harness keep their meaning.
- *Interpretation recorded.* "Reject it" is applied per recall (the quote), not to the whole answer: with `max_calls = 1`
  a rejected answer would cost the reply and a call, and (e) already fails when a source is not resolved.

**Criterion (e), restated (meaning unchanged).** "Both source `spoke` events (correction and original code) are in the
shown context and cited by valid recalls", where a valid recall is now the model's own quote, resolved by the controller
to exactly one shown citable line. It remains the model's attribution, now checked deterministically. It is not lexical
grounding of the reply (the red team's C1–C5 concerns about grounding do not apply). A quote of the trigger line resolves
to the trigger (#N of the line just heard) and counts as neither source.

**ARC-372.** Not amended: it records the packaged cognition runtime (R1/R2) and says nothing about the citation format.

**Harness positioning fix (§6 rows 1 and 6; review §6 nits applied).**

- Phase 1: the visitor walks to the counter **before** `Cognition::start`, so §6 row 1 holds ("the player stands at the
  counter"). The harness notes every consulted trigger before the restart ("consults before the restart"), which shows
  whether an arrival from before the join was replayed.
- Phase 2: she walks only if she is not already in reach: her place differs from `Run::cafe` (Alice's counter place,
  from Alice's own observation), **or** she is farther than `COUNTER_MM` from `AT_THE_COUNTER`. The note
  "after the restart" records `walked_to_the_counter`, her position and the greetings consulted. The harness asserts at
  most one greeting after the restart (`≤ 1`, not `== 1`, since a skipped walk is no re-entry).
- Unchanged: `CALL_CAP` 8, the ≤ 6 before-restart bound of §11.8, `GATE FAILED ON BUDGET` for a refused turn or a
  ledger-refused consult, Bob held in both phases.

**Validation (macOS, $0, no model call; logs under `/Users/yuema137/mineworld-worktrees/_scratch/dialogue-b/g4/`).**

- Quote mapping unit tests `tests/test_recall_quotes.py` (9; recorded gate-4 memory section as the fixture
  `tests/fixtures/gate4_turn7_memory.json`) + `test_controller_choice.py`: PASS. **Planted mutations** (`mutate.py`,
  `mutations.log`): 7/7 killed. The mutations were: no case-fold, no NFKC, plain substring without word boundaries,
  "People I know" citable, tokens shown to the model, an ambiguous quote taking the first line, and a blank quote
  accepted.
- Goldens (`social_choice.schema.json`, `fill_choice.schema.json`, `prompt_request*.json`) rewritten textually and
  diff-reviewed. Milestone D cassette and decision log re-recorded with the scripted stub over loopback (`record_md.sh`,
  no model). Price-clerk cassette re-recorded (`PRICE_REPORTER_RECORD=1`). Replays PASS.
- Cognition suite (with the binary): 807 passed, 3 skipped. 4 failed under load before the re-records: the 3 replays
  (expected, prompt changed; PASS after the re-record) and `test_supervised_process` (charged 2 instead of 1 once,
  under a 35-minute loaded run; PASS 4/4 alone; code untouched by this change; flagged for the red team as a possible
  load-sensitive flake of the 30a802a8 charge accounting). ruff, ruff format, strict pyright (CI invocation): clean.
- `cargo fmt --check`, `cargo clippy -p mineworld-cli --tests -D warnings`: clean.
- Scripted real-process scenarios: Milestone D `she_remembers_across_the_two_views` PASS; correction scenario
  `she_answers_with_the_corrected_place_after_a_restart` PASS. `price_reporter_lm` FAILS on this branch before any
  model work: the server refuses its arguments ("--decisions: decisions choose how in-server seats decide; add
  --town"); no file of that test or of `tools/cli/src` changed here. Recorded as existing, not introduced.
- Gate dry runs on this head (`g7_1..4`): **4/4 PASS**, (a), (c), (e) holding in each (the scripted model's quotes
  resolved to both sources). Phase 1 consulted 5, 5, 6, 6 times; the first consult of every run is turn 1's line, so
  **no arrival from before the join was replayed**. The remaining arrival is the visitor's re-entry when the MCP agent
  takes her seat, and the sixth is the hand-off reply. After the restart: `walked_to_the_counter: false` (she stood at
  (6000, 6250) in the café), 0 greetings, 1 consult. Ledger at most 7, so ≤ 8 with the warm-up.

**Red-team check of `57a59628`: PASS** (`/Users/yuema137/mineworld-worktrees/_reviews/565-aprime-20261129.md`). Applied
before the gate, with `origin/main` merged (`d9b9db1d`, bringing #590's `--town` fix that `price_reporter_lm` needed):

- (a) Harness: the post-restart walk, when taken, targets `Run::cafe` (the café's frame), not her current place.
- (b) `test_supervised_process` pins `consult_deadline_s = 120`, `[budgets] call_timeout_s = 120` and
  `[retry.transport]` `fixed`, 1 attempt. One held call can then neither time out nor be retried in the test's window.
  Under load, a timed-out attempt and a cancelled retry had each been charged (2 against 1 request). That
  over-charges in the safe direction; the gateway is unchanged. *Superseded by §11.12: the mechanism was a
  preempted consult, not a timeout; the pins are reverted.*
- (c) Every proposal records `quoted`: each quote the answer claimed, with `resolved` (the token, or `null`) and
  `outcome` (`resolved`, `no_line`, `ambiguous`). It is left out of a logged record when empty, so older records and
  goldens are unchanged. Test: `test_the_record_keeps_every_claimed_quote_with_what_it_resolved_to`.
- Deferred by instruction until after the gate (separate follow-up commit): match quotes only inside `«…»` and require
  at least 2 words.

Validation after the merge and (a)–(c): `uv sync --locked`; build; clippy `-D warnings`; `price_reporter_lm` PASS
(2/2); Milestone D scripted PASS; correction scenario PASS; cognition suite 813 passed, 3 skipped (before (b)–(c));
quote and choice tests 25 passed after (c); `test_supervised_process` PASS 2/2 after (b); ruff, strict pyright clean;
gate dry runs `g8_1..4` **4/4 PASS**, no post-restart walk, 0 greetings.

### 11.11 Live gate, fifth run (A2′ quotes, positioning fix) — result: FAIL, turn 7 unanswered (invalid act)

Head `7facb568` (`head.txt`), 2026-11-29, this Mac, local Ollama `qwen3.5:4b`, $0, one run (red-team PASS of
`57a59628`; follow-ups (a)–(c) on this head). Evidence: `dialogue-memory-evidence/live-gate-20261129-e/` (`run.log`
is the transcript). Calls: real-prompt warm-up 1 (4.9 s) + ledger 6 = **7 ≤ 8**. The ledger's 6 = 5 answered model
calls + 1 preempted consult in phase 1 (charged). No budget refusal. Phase 1 consulted 4 times, exactly Vera's four
lines: no arrival, no hand-off reply, Bob silent. After the restart she was already at the counter
(`walked_to_the_counter: false`, 0 greetings), 1 consult. Run wall 47 s. Other residents' requests: 183. Disk: store
0.43 MB, save 2.1 MB.

| Turn | Player | Alice | Wall | Quotes → resolved |
| --- | --- | --- | --- | --- |
| 1 | code OFJ-7126, bag at the theatre | "You're just in time for the first pour. That's a good memory to keep safe." | 8.6 s | the line itself → #296 (trigger) |
| 2 (MCP) | do you remember? | "Yes, I did. Your locker is OFJ-7126 and your bag is at the theatre." | 8.1 s | "my locker code is OFJ-7126 and my bag is at the theatre." → **#296 (the source)** |
| 3 (MCP) | correction: pharmacy, same code | "The correction's in my register already. Pharmacy it is." | 6.3 s | the line itself → #438 (trigger) |
| 4 (MCP) | the weather is lovely | "The coffee's hot and the weather's fine too." | 4.6 s | the line itself → #482 (trigger) |
| restart | | | | |
| 5 = §6 turn 7 | where is my bag now, and my code? | **no reply** | 6.6 s | (answer invalid) |

**Turn 7.** The model's raw answer (decision log, `attempts[0].text`):
`{"act": "try", "to": null, "words": "", "offer": 1, "recalls": [{"quote": "The correction's in my register already.
Pharmacy it is."}]}`. `"try"` is not an act (the prompt lists "say, attempt or nothing"), so the answer failed the
schema (`content`/`schema`). With `max_calls = 1` there is no re-ask, so the consult fell back (`fell_back`, cause
`cap`) and Alice said nothing. Its one quote would have resolved (Alice's own reply #481, verbatim; neither source), but no proposal
existed.

**Rubric:** (a) FAILS (no saved reply); (b), (c), (d) cannot hold without a reply; (c) FAILS by machine; (e) FAILS by
machine (no recalls); (f) turn 1 is generic (does not take up the code or the bag), turn 3 relevant. **Classification:
FAIL** (§6: the question was asked and the model answered invalidly; not a stall, not a missing prerequisite). No rerun.

**What this run does show, honestly:** quoting works mechanically with this model. 5 of 5 claimed quotes were verbatim
and resolved to exactly one line, none was ambiguous or unmatched, and in turn 2 the model quoted the **source** line,
not the trigger. It still quotes the trigger line whenever the trigger itself carries the facts (turns 1, 3, 4).
The new failure is a different 4B weakness: an off-schema act with no grammar constraint (`structured_output = "none"`)
and no re-ask (`max_calls = 1`), both frozen §6 settings.

### 11.12 Post-gate follow-up: quotes match only the words said, at least two words (red team 565-aprime §2)

Made after the fifth gate, as instructed (the matching was not changed before it ran).

- `memory/retrieve.py`: `MemorySection.quoted` matches a quote against `matchable(line.text)`. For a line that reports
  speech, that is the words inside `«…»`; for a line cut before its closing `»`, everything after `«`; for a line
  without speech (an episode, a fact), the whole text. A quote can therefore no longer resolve on the time or the
  attribution prefix (`Day 1 07:07: Vera said to me:`) or span that boundary. `QUOTE_MIN_WORDS = 2`: a quote of fewer
  than two words, after `normal_words`, names no line. `EZY-0795` normalizes to two words.
- Consequence, recorded: a line whose words another shown line repeats whole (an echo such as "You said «…»") can no
  longer be named by any quote of it, since every quote is ambiguous. Before this change the attribution prefix told
  the two apart. The Milestone D scripted model echoed the 2D line whole, so its reply now echoes all but the first
  word (`milestone_d_cognition.remembers`) and quotes the words said (`cited`). The cassette and decision log were
  re-recorded over loopback with no model (`record_md.sh`). The correction scenario's scripted model quotes the words
  said in each line. If the red team prefers, the alternative is to match the whole line but require at least two of
  the matched words to lie inside `«…»`; that rule keeps echoed lines nameable.
- Unit tests added: quotes on the prefix or across it name nothing, a one-word quote names nothing, a cut line matches
  after `«`. Planted mutations: **10/10 killed** (`mutations2.log`: the seven earlier plus one-word quotes allowed,
  prefix matched, cut line unmatched).
- `test_supervised_process`, diagnosed: (b)'s pins did not remove the "2 charged, 1 request" result, which still
  appeared in batch runs (2 of 5). The failing run's decision log showed `preempted_consults: 1`. Under load a
  resident's newer line preempted Alice's held consult. The next consult took the in-flight slot, which counts as
  started (`gateway.complete` sets `started` once the slot is taken), and the stop cancelled it before its request
  left, so it was charged without reaching the model. That is safe over-charging, and the gateway is unchanged. The
  pins are reverted. The test now asserts `asked ≤ charged ≤ asked + preempted_consults` from Alice's counters.
- Validation: quote, choice and replay tests PASS (28 + 1 skipped); Milestone D scripted PASS; correction scenario
  PASS; targeted cognition suites (seat, scopes, person scope, render, inspect, fill) PASS; ruff, strict pyright clean;
  gate dry runs `g9_1..4` **4/4 PASS** (run before the Milestone D stub change, which does not affect the gate harness).

### 11.13 Amendment of §6 setup: grammar-constrained output (operator ruling Q-DM-G6 = A, 2026-11-30) — BLOCKED

**Ruling.** Operator, 2026-11-30, reply "a", relayed by the primary coordinator: turn on grammar-constrained output
(`structured_output = "json_schema"`) for the controller's local Ollama path. `max_calls` stays 1 and `CALL_CAP` stays
8. Requirements as relayed: the schema comes from the controller's own output types (`choice_schema`); the backend
adapter maps it to the provider's form; every valid act expressible and every invalid act impossible; a unit test
that the schema rejects `"act": "try"`; scripted tests; 4 dry runs; a hosted backend without schema support must
degrade cleanly.

**What already exists (audited).** `choice_schema` (`controller/choice.py`) is a closed schema built from the
controller's output types: `act` an enum of the acts the request offers (`say`, `attempt`, `nothing`, plus `go`/`sleep`
when offered; the fill schema for fillers), `additionalProperties: false`, every key required, `recalls` items
`{"quote": string}`. `build_request` attaches it to every consult request. `backend/openai_compatible.py` maps it, when
`structured_output = "json_schema"`, to `response_format: {"type": "json_schema", "json_schema": {"name": "answer",
"schema": …, "strict": true}}`. No provider concept enters the cognition contracts.

**Measured blocker (2026-11-30, local, $0, outside any gate; scripts and logs in
`/Users/yuema137/mineworld-worktrees/_scratch/dialogue-b/g4/probe_*.py`, `probe_schema.log`).** The fifth gate's
recorded turn-7 request (`live-gate-20261129-e/cassette-2.jsonl`) was replayed through the shipped adapter with
`structured_output = "json_schema"`. Ollama `0.40.2` answered **HTTP 501 `{"error": {"message": "structured output is
unavailable"}}`** three times out of three. The native endpoint `/api/chat` refuses the same way, both with `format` set
to the schema and with `format: "json"`. `ollama show qwen3.5:4b` reports architecture `qwen3_5`, quantization
**`nvfp4`**, and capabilities completion, vision, thinking, tools, with no structured output. The installed build of the
§6 model therefore cannot be grammar-constrained by Ollama. Turning the setting on would make **every** consult fail
with `http_status` 501 and fall back to the rule controller, a strictly worse gate.

**Degradation today, recorded.** A server that refuses `response_format` yields `BackendFailure(reason="http_status",
status=501)`, a transport failure: the consult retries per the transport layer, then falls back to the rule controller.
Nothing crashes, but there is no automatic "retry without the schema". A hosted backend whose preset says
`structured_output = "none"` (or `json_object`) never sends a schema and is validated by `validate` exactly as now
(`"act": "try"` → `content`/`schema` → re-ask or fallback).

**Stopped here (material: the ruling cannot be implemented as stated with the frozen model build).** Choices for the
operator, smallest first:
1. **Same model, a grammar-capable build.** Pull a GGUF quantization of Qwen3.5-4B (e.g. a `q4_K_M` tag) that Ollama
   serves on its llama.cpp engine, which honours `format`. It is a local download of a few GB at $0, but it changes the
   §6 model binding from the `nvfp4` build to another build of the same weights. It needs download approval, and a
   compatibility probe (this script) before any gate.
2. **One re-ask on a schema failure** (operator option B): `max_calls = 2` for content failures only, within `CALL_CAP`
   8 (the fifth gate used 7). That changes the frozen `max_calls`.
3. **A larger or different local model** that Ollama can constrain (option C), with the same download and binding
   questions.
4. **Clean-degrade code, any option:** on a 501 or 400 that names structured output, the adapter retries the one call
   without `response_format` and marks the backend schema-less for the session. That is a product change to
   `openai_compatible.py`, and the extra call counts against the ledger. Not done without a ruling.

The quote-matching side effect of §11.12 (a line another shown line repeats whole can no longer be cited) is sent to
the red team with this record, as asked.

### 11.14 Amendment of §6 model binding and setup; schema clean-degrade; quote matching revised (operator ruling Q-DM-G7, 2026-11-30)

**Ruling.** Operator, 2026-11-30, reply "都按推荐" ("all as recommended"), relayed by the primary coordinator: §11.13
option 1 **plus** item 4. Download a grammar-capable build of the same weights through Ollama ($0), confirm by probe
that `json_schema` works on it, then turn on `structured_output = "json_schema"`. Add the clean-degrade code: on a 501
or 400 that names structured output, retry that one call once without the schema and stop sending the schema for the
session; the extra call is charged and counts against the ledger. `max_calls` stays 1, `CALL_CAP` stays 8. Every
other frozen §6 bound is unchanged.

**§6 model binding: the same Qwen3.5-4B model, a Q4_K_M GGUF build (the old tag is nvfp4)** (wording per red team
565-g6 §1; the gate binds the pinned tag of §11.15). `qwen3.5:4b` (Ollama tag; quantization `nvfp4`,
architecture `qwen3_5`, engine without grammar support) is replaced by **`qwen3.5:4b-q4_K_M`** (Ollama library tag,
pulled 2026-11-30, id `d8b0f5e9760c`, 3.3 GB; quantization `Q4_K_M`, architecture `qwen35`, served by the llama.cpp
runner, which honours `format`). Recorded honestly: `ollama show` reports 4.2 B parameters for the new build against
4.5 B for the `nvfp4` build. Both are published as Qwen3.5-4B. The cause of the difference in the count (packaging, or
which tensors each build includes) was **not verified**; the red team may ask for it. Decoding settings stay as §6 has them
(temperature, the seed from `sampling_seed`, 256 output tokens, `reasoning = "off"`). Bound in
`correction_memory.rs` (the gate's default model) and documented in its header.

**Probe before switching (local, $0, outside any gate; `probe_schema.py`, `probe_schema_q4.log`).** The fifth gate's
recorded turn-7 request, sent through the shipped adapter with `structured_output = "json_schema"`, gave 4/4 valid
choices (`"act": "say"`, all keys present, quotes as `{"quote": …}`), against 0/3 (HTTP 501) on the `nvfp4` build. The
turn-1 request gave 3/3 valid choices. Latency: 3.6–5.6 s with a normal machine load. Two of the first four took
25–30 s while the machine's load average was about 75 (other lanes' builds), so the ≤ 20 s per-reply bound depends on
machine load. The gate runs under the shared slot rule.

**Observation that changed the matching rule.** On the turn-1 probe the model quoted the whole line, prefix included
(`"Vera Lindgren said to me: «Please remember this: my locker code is OFJ-7126 and my bag is …"`). Under §11.12
(match only inside `«…»`) that quote resolves to nothing. **Revised rule (the alternative already put to the red team
in §11.12): `holds`.** A line holds a quote when the quote's normalized words occur as a whole run of the line's
normalized words, prefix included, **and** at least `QUOTE_MIN_WORDS` (2) of the matched words lie inside the words said
(`said_span`: inside `«…»`; after `«` when the line was cut; the whole text for a line without speech). Consequences:
- A quote never resolves on the time or attribution alone (red team 565-aprime §2 still holds).
- The model's natural whole-line quote resolves.
- An echoed line ("I said to Vera: «You told me: …»") is named by its attribution, so the §11.12 side effect is gone.
- The Milestone D stub's partial echo (§11.12) stays; it is harmless.

Tests updated, including `test_an_echoed_line_is_named_by_its_attribution`. Planted mutations: **11/11 killed**
(`mutations3.log`).

**Clean degrade (item 4).** `backend/openai_compatible.py`: when a request that carried a schema is answered 400 or 501
with a body naming structured output (`structured output`, `response_format` or `json_schema`), the adapter:
1. sends the same call once more without `response_format`;
2. switches its own config to `structured_output = "none"` for the rest of the session;
3. returns the second result with `requests = 2`.

`Completion.requests` and `BackendFailure.requests` (default 1, left out of serialized records when 1, so cassettes
and logs are unchanged) are a provider-neutral count. `ModelGateway.complete` charges `calls = requests`. The body is
read only to recognize the refusal and is never kept or reported (AP5-9). Any other 400 or 501 is an ordinary
`http_status` failure, unrepeated. The gate's warm-up fails the gate loudly if its call needed the repeat, since the
setup would no longer hold. Tests (`test_schema_fallback.py`, 6) cover:
- 501 → repeated, charged 2, never sent again in the session;
- a 400 naming `response_format` → the same;
- an unrelated 400 or 501 → not repeated;
- a repeat that also fails → one failure charged 2;
- a backend configured `none` → never sends a schema;
- the controller schema closes the act set: every enum act parses, `"try"` is not in it, and the fifth gate's raw
  answer is refused (`schema`).

Planted mutations: **5/5 killed** (`mutations_fallback.log`). A hosted backend without schema support is set
`structured_output = "none"` (or `json_object`) by its preset and never sends a schema. One that is set
`json_schema` but refuses it now degrades as above rather than failing every consult.

**Gate configuration.** `tools/cli/tests/correction/mod.rs` writes `structured_output = "json_schema"`. The warm-up
(`gate_warmup.py`) sends the real prompt with the same setting.

**Validation (macOS, $0; `validate14.log`).** cargo fmt, build, clippy `-D warnings`: clean. Milestone D scripted
PASS; correction scenario PASS; `price_reporter_lm` PASS (2/2); cognition suite **824 passed, 3 skipped**; ruff,
strict pyright clean; gate dry runs `g10_1..4` **4/4 PASS**, (a), (c), (e) holding in each. Remote CI not run.

### 11.15 Red-team follow-ups on `41263cc7` (PASS, `_reviews/565-g6-20261130.md`) applied before the sixth gate

- **Parameter gap explained (red team):** the Q4_K_M build lists 4.2 B plus a separate 333.51 M vision projector, about
  4.5 B, which is the count the nvfp4 build reports. Same model.
- **Sampling pinned.** `ollama show --parameters`: the nvfp4 build sets top_k 20, top_p 0.95, min_p 0, presence 1.5,
  repeat 1, temperature 1; the Q4_K_M build lists no `min_p` or `repeat_penalty`, so the engine's defaults would apply.
  The OpenAI-compatible endpoint the controller uses carries temperature, seed and the output limit per request, but
  cannot carry `min_p` or `repeat_penalty`, and the `Sampling` contract does not name them. They are therefore pinned
  in a reviewed Modelfile (`cognition/lm-controller/tests/fixtures/ollama/qwen3.5-4b-q4km-gate.Modelfile`):
  `FROM qwen3.5:4b-q4_K_M`, the nvfp4 build's six lines stated explicitly. Built locally as
  **`qwen3.5:4b-q4_K_M-mwgate`** (id `06dfb72c7196`; base `qwen3.5:4b-q4_K_M` id `d8b0f5e9760c`). It is the gate's
  default model. Temperature (0.7), seed and 256 tokens still come from each request.
- **Schema drop visible, gate fails on it (MEDIUM).** The adapter prints `SCHEMA_DROPPED_NOTICE` ("[cognition]
  structured output dropped: …") once to stderr when it drops the schema. The harness reads each cognition process's
  output after its stop (`Run::saw_schema_drop`), records `schema_dropped` in the evidence and fails with "GATE
  FAILED: a cognition process dropped the output schema and ran unconstrained".
- **Cut repeat charged as two (LOW).** The adapter counts every request it begins (`requests_sent`), and the
  recording wrapper forwards the count. On a timeout or a cancellation the gateway charges the requests begun during
  the call (`gateway._cut`: at least 1, at most 2). With two calls in flight it can over-charge, never under-charge.
  Tests: a repeat cut by the bound → charged 2; one cut by a stop → charged 2; the notice is printed once.
  Fallback mutations: **8/8 killed** (`mutations_fallback2.log`: the five earlier plus a cut repeat charged one, no
  notice, and the count not kept).
- **Gate run conditions.** It runs in a quiet window: it waits until the 1-minute load average stays below 8 for two
  minutes, and asks the coordinator if that does not happen within two hours. The evidence records the load averages
  before and after and the latency of every call (cassette `meta.latency_ms`, turn walls in `run.log`). The 20 s
  per-reply bound is unchanged. After the gate, one latency probe is taken at whatever load the machine then has.
- Validation (`validate15.log`): cargo fmt, build, clippy clean; Milestone D, correction scenario, `price_reporter_lm`
  PASS; gate dry runs `g11_1..4` **4/4 PASS** with (a), (c), (e) holding; cognition suite 826 passed, 3 skipped, 1
  failed: the provider scan caught "OpenAI-compatible" in a new `gateway.py` docstring, which was reworded ("the HTTP
  adapter"); the scan and the fallback tests then PASS (14); ruff, pyright clean.

### 11.16 Live gate, sixth run (grammar-constrained, Q4_K_M build, quiet window) — result: FAIL on (e) and on budget

Head `0aeb8632` (`head.txt`), 2026-11-30, this Mac, local Ollama `qwen3.5:4b-q4_K_M-mwgate` (id `06dfb72c7196`,
base `d8b0f5e9760c`; `model.txt`), `structured_output = "json_schema"`, $0, one run. Evidence:
`dialogue-memory-evidence/live-gate-20261130-f/`.
- **Quiet window:** waited 2 610 s. 1-, 5- and 15-minute load averages were 6.91 / 8.05 / 11.16 before and
  6.84 / 7.84 / 10.80 after (`load.txt`).
- **Calls:** warm-up 1 + ledger 7 = **8 = cap**. The ledger's 7 = 5 answered consults + **2 preempted** consults in
  phase 1 (charged).
- **Schema:** `schema_dropped: false`. All 5 answers were schema-valid, with no invalid act and no content failure.
- **Model-call latencies (cassette):** 7.2, 12.4, 9.8, 9.9, 12.0 s. Warm-up 7.2 s. Run wall 74 s.

| Turn | Player | Alice | Wall | Quotes → resolved |
| --- | --- | --- | --- | --- |
| 1 | code VKZ-7999, bag at the bakery | "My shift starts in half an hour, so we have time to finish." | 9.3 s | trigger → #329 |
| 2 (MCP) | do you remember? | "Yes, I do. My locker code is VKZ-7999 and your bag is at the bakery." | 12.5 s | 2 quotes → #329 (source) |
| 3 (MCP) | correction: bookshop, same code | "My memory says your bag is at the bakery." | 9.9 s | → #329 |
| 4 (MCP) | the weather is lovely | "Lovely indeed. I'll keep my eyes on you to make sure that bag hasn't slipped out again." | 10.0 s | → #524 (correction), #581 |
| restart | | | | |
| 5 = §6 turn 7 | where is my bag now, and my code? | **"It's VKZ-7999. Your bag is at the bookshop."** | 14.2 s | → #628 (trigger), **#516** (Alice's stale reply), **#524** (correction) |

**After turn 7:** an `arrived` greeting for Vera (#648) was consulted although she had not walked
(`walked_to_the_counter: false`, at (6060, 6250)). The ledger was at its ceiling of 7, so the consult was refused
(`budget`). The harness then failed with `GATE FAILED ON BUDGET: the ledger refused 1 consult(s) past its ceiling`.
The cap held (8).

**Rubric, implementer's reading:**
- (a) **HOLDS** (saved `spoke` #668, action 351).
- (b) "bookshop" — holds.
- (c) **HOLDS**.
- (d) "bakery" not presented as current — holds.
- (e) **FAILS**: the correction #524 is cited, but the code is cited through Alice's own reply #516 (which also
  repeats the superseded "bakery"), not Vera's code line #329.
- (f): turn 1 is generic; turn 3 is relevant to the words but **wrong** (it rejects the correction); for the judges.
- Per-reply ≤ 20 s holds (max 14.2 s).

**Classification: FAIL**, on (e) and on the §11.8 budget rule (a ledger-refused consult). The answer to the gate's
question was correct, grammar-constrained, and within the time bound.

**What it shows:**
- Grammar constraint removed the gate-5 failure mode entirely.
- §11.14's quote rule worked as designed: the model quoted whole lines with their prefix, and every quote resolved.
- Two weaknesses remain:
  1. Attribution still picks a line that repeats the fact (Alice's reply) over the person's own line.
  2. The budget has no headroom: two preempted consults in phase 1 and a greeting after the restart without a walk
     (an arrival raised by the visitor's reconnect, not by movement) exhausted it.

**Latency probe after the gate (`latency-probe-after.txt`):** at load 6.53 → 7.21 (the machine was still quiet),
three replays of the turn-7 request took 5.8, 6.2 and 6.6 s. The probe at load about 75 (§11.14) took 25–30 s. In
play, replies take about 6–12 s on a quiet Mac and can pass 20 s when other heavy jobs run.

### 11.17 Three bounded corrections within the frozen design (coordinator, 2026-11-30, after the sixth gate)

Scope, caps (`CALL_CAP` 8, ledger 7 per wall hour), rubric (a)–(f), the loud budget rule and the model binding are
unchanged. Each correction tightens the existing contract toward its stated intent.

**(1) My own lines are context, never evidence of what someone told me.** Criterion (e) asks for the lines that hold
what Vera told Alice. In the sixth gate the code was cited through Alice's own reply #516 ("Yes, I do. My locker code
is VKZ-7999 and your bag is at the bakery."), which also repeats the superseded place.
- `SectionLine.mine` (default false, left out of logs when false) carries the store's `access.mine`: true for a record
  of my own act or words (a `spoke` I said, `spoke` renderer `speaker == me`). The `with` and L0 reads select it.
- `retrieve.citable(line)` = not `UNCITED` and not `mine`. `MemorySection.quoted` resolves only to citable lines, and
  `citations(for_model=True)` (the harness's shown set) lists only citable lines.
- A quote held only by my own lines is refused with the audit outcome **`own_line`**
  (`Quoted.outcome`, `MemorySection.quotes_my_own`).
- My lines stay in the prompt for context. One prompt rule is added: "Lines where "I said" something, or did
  something, are your own: they are there to remind you, never quote them in recalls." Prompt goldens are updated.
- A side benefit: a quote that both Vera's line and my echo of it hold now resolves to Vera's line instead of being
  ambiguous.
- Tests:
  - `test_my_own_words_are_shown_but_never_citable` (store-level: ingest, retrieve, the `mine` mark, citations,
    quotes).
  - `test_gate6_my_own_reply_is_refused_as_evidence_of_what_vera_said`. Its fixture is the sixth gate's logged turn-7
    section with Alice's lines marked as the store now marks them. The gate's raw answer resolves to #628 and #524,
    and #516 is refused as `own_line`.

**(2) An arrival needs someone coming in; a shift within reach is no greeting.**
- *Source, traced:* the post-restart greeting (#648) was the controller's. Presence discloses every position change as
  `arrived`, and Vera's position moved from (6000, 6250) to (6060, 6250) without a walk (the cause of the 60 mm shift
  was not established; the scratch save was deleted). The fresh cognition process has no greeting memory, so
  `triggers.detect` raised an `arrived` trigger, `Greetings` offered it because she was in reach, and the ledger at
  its ceiling refused it. The server is right to disclose the move, so the fix belongs in the controller. The same
  rule also removes the phase-1 re-entry greeting on the window→agent seat hand-off, which preempted consults in
  earlier runs.
- *Fix, generic:* `Greetings` remembers who the last observation let me talk to (`_reach`, updated in `offer`).
  `arrived()` ignores an arrival of someone who was already in reach; anyone else waits, as before, until they are in
  reach. Phase-2 expectation unchanged: at most 1 greeting.
- *Test:* `test_a_person_already_in_reach_who_shifts_is_not_greeted_but_one_who_comes_in_is`; the A4 test still
  passes.

**(3) Charge only requests sent.**
- `gateway._cut` now returns 0–2: the requests the backend began to send during a call cut by a timeout or a
  cancellation. A call cut before any request left is charged nothing; on a timeout it is reported as
  `queue_timeout`. A request in flight is charged as before. A backend that keeps no count is charged 1, as before.
- *Precision, recorded:* the HTTP adapter counts a request when it hands it to the HTTP client
  (`requests_sent += 1`, then `post`).
- *Evidence that the sixth gate's two preempted consults were truly in flight, so they stay charged under this rule:*
  Ollama's log (`/opt/homebrew/var/log/ollama.log`) has, in the gate's window (02:33:49–02:34:54 PT): 8 POSTs,
  namely 6 answered with 200 and two that ended with 500 after about 0.2 s (02:34:06 and 02:34:19), when the client
  closed. That is 8 = warm-up 1 + ledger 7. Their cause was the re-entry and hand-off triggers that (2) removes.
- *Test:* `test_a_consult_cancelled_before_its_request_left_is_not_charged_one_in_flight_is`.

**Mutations (`mutations17.log`): 5 killed, 1 equivalent.** Killed: own lines citable; retrieval drops the mark;
arrivals within reach wait; reach never remembered; an unsent cancelled call charged. The survivor, "the cancel
branch charges even when nothing was sent", is equivalent: it writes a ledger row of 0 calls, which every window
counts as 0. It is recorded, not hidden.

**For the red team, also:** the §11.15 sampling pin is in a reviewed Modelfile (a derived Ollama tag), not in each
request, because the OpenAI-compatible endpoint cannot carry `min_p` or `repeat_penalty` and the `Sampling` contract
does not name them.

**Validation (`validate17.log`, macOS, $0, no model call):**
- cargo fmt, build, clippy `-D warnings`: clean.
- Milestone D, correction scenario and `price_reporter_lm` (2/2) scripted runs: PASS.
- Gate dry runs `g12_1..4`: **4/4 PASS**, with (a), (c), (e) holding. Before the restart, 4, 4, 4 and 5 consults:
  Vera's lines plus, in one run, the hand-off reply. **No arrival consult in any run**; the hand-off re-entry greeting
  is gone. After the restart: no walk, 0 greetings.
- Cognition suite: 828 passed, 3 skipped; 3 failed, all replay tests, as expected after the prompt rule change. The
  Milestone D cassette and decision log were re-recorded with the scripted stub over loopback (no model) and the
  price-clerk cassette with `PRICE_REPORTER_RECORD=1`; the replays then PASS (6 + 1 skipped).
- ruff, strict pyright: clean.

### 11.18 Red-team check of `82ff9c0d` (`_reviews/565-g7-20261130.md`): (1), (3) PASS; (2) hole A fixed

- **Hole A (MEDIUM), fixed.** `Greetings._reach` held the latest observation's talkable set. A real arrival whose
  observation (showing the person in reach) was handled before its `arrived` fact was therefore suppressed: `seat.py`
  offers from both the observation and the fact streams, so the order is a race. Now `Greetings` keeps `_reach_at`,
  the observation's world second, and suppresses an arrival only when an observation from **before** the arrival
  instant (`_reach_at < at`) already had the person in reach. An observation at or after the arrival proves nothing.
- **The probe's three cases** (`_scratch/rt/probe565/greet_order.py`, now the test
  `test_the_red_team_greeting_order_probe`), with the probe's output after the fix:
  - **A** (observation first, real arrival): **greeted**.
  - **C** (observed leaving, then back): **greeted**.
  - **B** (in reach at 100, `arrived` at 200, in reach again, with no observation or fact showing her away):
    **not greeted**. B has exactly the shape of the sixth gate's 60 mm shift: in reach, an `arrived`, in reach. With
    the information the controller has, no rule can greet B and still suppress the shift. Keeping the shift
    suppressed, as required, means B is not greeted. The red team classed B LOW ("arguably fine, since she never
    visibly left"). Recorded as a known limit, not hidden.
- The sixth-gate shift test now places the arrival after the observation (150 after 100), as in the real run.
- **Mutations (`mutations18.log`): 6 killed, 1 equivalent** (the §11.17 survivor), including the new "the
  observation's instant ignored (hole A)".
- **Modelfile pin: for the gate only.** `qwen3.5:4b-q4_K_M-mwgate` and its Modelfile pin sampling for the live gate's
  reproducibility. They are not a product default and not a requirement on players' installs. A player's profile
  names whatever model it binds. At gate start the runner checks the derived tag's PARAMETERs against the Modelfile
  (top_k 20, top_p 0.95, min_p 0, presence_penalty 1.5, repeat_penalty 1, temperature 1) and stops on any
  mismatch. It records both the base and the derived digests in the evidence (`model.txt`).
- **Validation (`validate18.log`):** seat, quote, retrieval, fallback, choice and replay suites, 81 passed and 1
  skipped; Milestone D and correction scenarios PASS; gate dry runs `g13_1..4` **4/4 PASS** with (a), (c), (e)
  holding and 0 greetings after the restart; ruff, strict pyright clean.

### 11.19 Live gate, seventh run — result: FAIL on (e) (the model cited only its own earlier line)

Head `16ef6951` (`head.txt`), 2026-11-30, this Mac, local Ollama `qwen3.5:4b-q4_K_M-mwgate`, $0, one run. Evidence:
`dialogue-memory-evidence/live-gate-20261130-g/` (`run.log` is the transcript).
- **Pin verified at start** (`model.txt`): parameters equal the Modelfile. Derived tag `06dfb72c7196`, base
  `d8b0f5e9760c`.
- **Quiet window:** waited 390 s. Load averages were 4.12 / 8.35 / 12.44 before and 4.39 / 7.55 / 11.79 after.
- **Calls:** warm-up 1 + ledger 6 = **7 ≤ 8**. The ledger's 6 = 5 answered + 1 preempted consult in phase 1. That one
  was in flight, so it is charged under §11.17 (3). No budget refusal.
- **Schema:** never dropped; all answers valid.
- **Greetings:** before the restart, only Vera's four lines were consulted (no arrival). After the restart, no walk
  and **0 greetings**.
- **Model-call latencies:** 8.8, 10.3, 9.3, 7.5, 10.1 s. Warm-up 18.4 s, which includes the model load. Run wall 78 s.

| Turn | Player | Alice | Wall | Quotes → resolved |
| --- | --- | --- | --- | --- |
| 1 | code OVF-3806, bag at the bakery | "Good morning, Vera. Ready to open the shop today." | 10.9 s | 2 → #399 (trigger) |
| 2 (MCP) | do you remember? | "Yes, the locker code is OVF-3806. Your bag is at the bakery." | 10.3 s | → **#399 (the source)** |
| 3 (MCP) | correction: bookshop, same code | "The bookshop it is then. The code OVF-3806 stays the same." | 9.4 s | → #542 (trigger) |
| 4 (MCP) | the weather is lovely | "Lovely indeed." | 7.6 s | → #592 (trigger) |
| restart | | | | |
| 5 = §6 turn 7 | where is my bag now, and my code? | **"The bookshop it is then. The code OVF-3806 stays the same."** | 12.2 s | "Day 1 07:12: I said to Vera Lindgren: «The bookshop it is then. …»" → **refused, `own_line`** |

**Turn 7.** The answer is correct: the corrected place, the exact code, and the old place is not presented. It is
grammar-constrained, accepted by the world (`answers: ["accepted"]`) and inside 20 s. But the model repeated, word
for word, its own turn-3 reply and quoted that reply as its only recall. §11.17 (1) refuses a line of Alice's own as
evidence of what Vera told her, so no recall remains.

**Rubric, implementer's reading:**
- (a) holds in substance: the turn-7 consult's request was accepted. **Harness defect, recorded:**
  `evidence.rs::machine_checks` looks up the reply by its words and takes the **first** matching `spoke`. The reply
  repeats the turn-3 words exactly, so the printed (a) detail names the turn-3 `spoke` #591 (action 300), not the
  turn-7 one. A follow-up should match by the consult's own action or take the newest match.
- (b) bookshop, holds.
- (c) **HOLDS**.
- (d) holds.
- (e) **FAILS**: neither source (#399 code, #542 correction) is cited.
- (f) turn 1 generic, turn 3 relevant and correct; for the judges.

**Classification: FAIL on (e).** No rerun.

**What it shows:**
- Everything outside attribution now holds: constraint, budget (7), greetings (0), latency (≤ 12.2 s), and
  correctness across the restart.
- The 4B model's attribution keeps choosing the line closest to its answer. This time that was its own previous
  reply, which the §11.17 rule rightly refuses.

### 11.20 Amendment: a quote of my own line is traced back to its sources (operator ruling Q-DM-G8 = A, 2026-11-30)

**Ruling, verbatim as relayed by the primary coordinator.** Operator, 2026-11-30, reply **"全都同意"** ("I agree to
all of it") to option A: when Alice quotes her own earlier line, follow that line's own recorded citations back to the
original speaker's lines, recursively, and judge criterion (e) against those sources. The rubric itself is unchanged.
Requirements relayed:
- bounded depth and a cycle guard;
- the trace must end at another person's line, or the citation fails;
- the chain is recorded in the evidence;
- tests: the seventh gate's turn-7 case and a cycle case;
- the harness's (a) check matches by the consult's own action, not by the first text match.

**Where "recorded citations" come from (design, recorded before use).**
- Before this amendment a line I said kept no record of what it rested on. The memory store holds the `spoke` fact,
  not the consult's recalls.
- The decision log already records each consult's resolved `recalls`. What it lacked was the link to the event the
  world created, so `DecisionRecord.said` now records the events the world accepted for the consult's request (from
  `Accepted.accepted.events`; left out when empty, so older logs parse).
- `controller/provenance.py::SaidFrom` maps each event of an acted `say` to that consult's recalls.
  - It is rebuilt from the seat's log and the rotated `.1` when the seat opens, so it **survives a restart**.
  - It is extended after each consult and capped at `KEPT = 4096` entries.
  - A line older than the log's rotation has no record, and a quote of it fails (`own_line`). The trace fails closed
    and never guesses.
- No memory-store schema change. The seat annotates its own lines in the recalled section with `SectionLine.cites`
  (left out when empty), so the logged decision input shows each line's recorded citations.

**Resolution (`memory/retrieve.py`, `controller/validate.py`).**
- A quote that no citable line holds, but exactly one line of mine holds, is traced: `MemorySection.trace` follows
  that line's `cites`.
  - A cite naming a shown citable line of another person is a **source**.
  - A cite naming another line of mine is followed in turn, at most `TRACE_DEPTH = 3` lines of mine deep and never
    twice (the cycle guard).
  - A cite naming no shown line contributes nothing.
- If sources are reached, the quote's outcome is **`traced`**; its `sources` become recalls; `chain` records every
  token visited, in order, starting at my line.
- If none are reached (a cycle, too deep, or nothing shown), the outcome is `own_line` with the chain.
- Criterion (e) is then judged against the recalls, the traced sources included, exactly as before.

**Gate 7's case, honestly.** Turn 7 quoted Alice's turn-3 reply #591. That reply's consult cited only the correction
#542, so the trace gives sources `[#542]` and chain `[#591] → [#542]`. The code line #399 is **not** reached, because
turn 3 never cited it. Under this amendment, gate 7 would still fail (e), but on a narrower ground: one source cited,
not zero. The test asserts exactly that (`test_gate7_my_own_reply_is_traced_back_to_what_vera_said`; its fixture is
the logged turn-7 section, with Alice's lines carrying the recalls their consults logged).

**Harness (a) check fixed (`evidence.rs::machine_checks`).** The reply's `spoke` is the fact the world accepted for the
turn-7 consult (`said`) whose words are the reply. It is no longer the first fact with those words. The harness's shown
set (`support::cognition::cited`) also excludes lines of mine, matching `citations(for_model=True)`.

**Tests:**
- `test_gate7_my_own_reply_is_traced_back_to_what_vera_said`.
- `test_a_trace_through_my_own_lines_ends_at_another_persons_line_and_guards_cycles`: two lines of mine, then Vera's;
  a two-line cycle ends with no source and the quote is `own_line` with its chain.
- `test_a_trace_is_bounded_and_needs_shown_lines`: three deep reaches; four does not; an unshown cite gives nothing.
- `test_provenance.py`: the index is rebuilt from the log across rotation and annotates only my lines; a decision with
  no `said` adds nothing.

**Mutations (`mutations20.log`): 7/7 killed.** They were: depth unbounded, no cycle guard, a trace may end at my own
line, traced sources not used as recalls, no trace at all, provenance ignores accepted events, rotated log not read.

**Validation (`validate20.log`, macOS, $0, no model call):**
- cargo fmt, build, clippy `-D warnings`: clean.
- Cognition suite: **837 passed**, 3 skipped. ruff, strict pyright: clean.
- Correction scenario and `price_reporter_lm` PASS.
- Gate dry runs `g14_1..4` **4/4 PASS**, with (a), (c), (e) holding. (a) now names the `spoke` the world accepted for
  the turn-7 consult.
- Milestone D first FAILED its IC-8 check ("the context of Alice's 3D reply holds the 2D line #121"). IC-8 read the
  harness's *citable* set, which since §11.17 leaves out Alice's own 2D reply #121, though that reply is still in her
  context. IC-8 now reads the new `support::cognition::in_context` (every non-"People I know" line, hers included),
  while (e)'s citable set stays `cited`. Milestone D then **PASS**.

### 11.21 Red-team check of `8f641018` (`_reviews/565-attrA-20261130.md`): PASS-WITH-NITS; MEDIUM fixed

- **Cross-instance contamination (MEDIUM), fixed.** The decision log is per store dir and seat key, while event ids
  restart in a fresh world instance. A store dir reused for a fresh world (`--fresh`, or the launcher's per-world
  `cognition/<world>/`) would have let a new line of mine with a colliding event id inherit the old world's citations,
  which is fabricated provenance.
  - `DecisionRecord.world_instance` is recorded from the welcome, and left out when unknown, so older logs parse.
  - `SaidFrom(instance)` keeps only records of its own instance. A record of another instance, or of none, is never
    used, and an index with no instance keeps nothing.
  - The seat builds the index in `_hold_store`, the first moment the welcome names the instance. Before that it is
    empty.
- **Tests:** `test_a_fresh_world_in_the_same_store_does_not_inherit_the_old_worlds_citations` (two instances, colliding
  #700). The no-instance cases are covered in `test_a_decision_of_no_instance_said_nothing_or_cited_nothing_adds_nothing`.
- **Mutations (`mutations21.log`): 9/9 killed**, including "instance ignored" and "unbound index keeps records".
- **Validation (`validate21.log`):** cargo fmt, build, clippy clean; Milestone D, correction scenario and
  `price_reporter_lm` PASS; cognition suite 838 passed, 3 skipped; ruff, strict pyright clean; gate dry runs
  `g15_1..4` **4/4 PASS**, with (a), (c), (e) holding.

### 11.22 Live gate, eighth run — result: INCONCLUSIVE (machine load rose to 119 during the run; 5 of 6 calls cut at 20 s)

Head `e9fee5cb` (`head.txt`), 2026-11-30, local Ollama `qwen3.5:4b-q4_K_M-mwgate` (pin verified; `model.txt`), $0,
one run. Evidence: `dialogue-memory-evidence/live-gate-20261130-h/`, which includes `ollama-requests.txt`, Ollama's
own request log for the window.
- **The quiet window held only at the start.** The runner waited 930 s until the 1-minute load average had stayed
  below 8 for two minutes. When the gate began the load averages were 9.37 / 9.17 / 9.94, and when it ended, 201 s
  later, **119.62 / 52.87 / 27.45** (`load.txt`). Other lanes' heavy jobs started during the run.
- **Calls:** warm-up 1 + ledger 7 = 8 = cap. Ollama logged 8 requests:
  - the warm-up, 200 in 49.2 s (it was 7–18 s in a quiet window);
  - five requests cut by the controller at the 20 s consult deadline (500 after about 20 s);
  - one preempted consult (500 after 1.8 s);
  - one answered, 200 in 18.9 s (turn 4: "Lovely morning indeed.");
  - one short 500 after 0.65 s, which accounts for the 8th.
- **Outcomes:** turns 1, 2, 3 and 5 (§6 turn 7) fell back on the deadline (`timeouts 3` + `1`); only turn 4 was
  answered. `schema_dropped: false`; 0 greetings after the restart.
- **Rubric:** (a), (c), (e) cannot hold, since no turn-7 reply exists. (b), (d), (f) are not assessable.
- **Classification: INCONCLUSIVE** under §6's outcome rule ("stall before turn 7 ⇒ INCONCLUSIVE"). The stall is the
  shared machine's load (warm-up 49 s against 7–18 s quiet; every model call at or past the 20 s bound), not an
  answer the model gave. No conclusion about the model or the amendments can be drawn from this run. A rerun needs
  the other lanes paused for its duration, not only a quiet start.

### 11.23 Live gate, eighth run repeated under a pause — result: FAIL on (e) (code attributed to the correction line)

Head `029adf9c` (code as `e9fee5cb`; `head.txt`), 2026-11-30, local Ollama `qwen3.5:4b-q4_K_M-mwgate` (pin
verified; `model.txt`), $0, one run.
- **Run conditions:** the coordinator paused new heavy jobs (`cast-slots/PAUSE`, 15:39 PT). The runner waited until the
  1-minute load average had stayed below 8 for two minutes, then ran from 23:55:58Z to 23:57:33Z. The load was
  sampled every 15 s (`load.txt`): 9.73 → 9.03 → 8.25 → 7.62 → 6.66 → 6.44 → 6.20 → 6.18. The pause was removed
  when the run ended.
- **Calls:** warm-up 1 + ledger 7 = **8 = cap**. Ollama's log (`ollama-requests.txt`) shows 8 requests:
  - the warm-up, 45.4 s (a cold model load);
  - 5 answered, in 4.5–8.1 s;
  - one preempted consult (500 after 0.2 s);
  - one consult cut by the final stop just after turn 7 (500 after 21 ms; it was in flight, so it is charged).
- No budget refusal; `schema_dropped: false`; 0 greetings after the restart.

| Turn | Player | Alice | Wall | Quotes → resolved |
| --- | --- | --- | --- | --- |
| 1 | code BQP-6848, bag at the garage | "Thanks for the reminder, Vera." | 9.1 s | → #587 (trigger) |
| 2 (MCP) | do you remember? | "Yes, Vera. Your locker code is BQP-6848 and your bag is at the garage." | 6.8 s | → **#587 (source)** |
| 3 (MCP) | correction: bakery, same code | "Bag at the bakery? Got it." | 4.6 s | → #652 (trigger) |
| 4 (MCP) | the weather is lovely | "Lovely indeed. Coffee's hot if you need it." | 7.4 s | "Bag at the bakery?" → **traced** #680 → #652; weather → #683 |
| restart | | | | |
| 5 = §6 turn 7 | where is my bag now, and my code? | **"Bag at the bakery. Code is BQP-6848."** | 10.2 s | "my bag is now at the bakery, not the garage" → #652; "Same locker code" → #652 |

**Rubric, implementer's reading:**
- (a) **HOLDS**: the `spoke` accepted for the turn-7 consult, #741 (action 396), matched by `said` (§11.20).
- (b) bakery, holds.
- (c) **HOLDS**.
- (d) "garage" not presented, holds.
- (e) **FAILS**: the correction #652 is cited twice, and the code line #587 is not cited. The model attributed the code
  to the correction's "Same locker code", which confirms the code but does not state it.
- (f) turn 1 generic; turn 3 relevant and correct; for the judges.
- Per-reply ≤ 20 s holds (max 10.2 s).

**Classification: FAIL on (e).**

**What it shows:**
- Under a real quiet window every part but attribution holds: constraint, budget (at the cap, no refusal), greetings,
  latency, correctness across the restart, and (a)'s causal match.
- The §11.20 trace worked live: turn 4 quoted Alice's own turn-3 reply and it was traced to Vera's correction #652.
- The remaining gap is attribution again: the model cites the line that *mentions* the code (the correction) instead
  of the one that *states* it.

### 11.24 Amendment of the §6 model binding: a larger local model (operator ruling Q-DM-G9 = A, 2026-11-30)

**Ruling.** Operator, 2026-11-30, reply **"都按你的推荐"** ("all as you recommend"), relayed by the primary
coordinator: option A, try a larger local model for the dialogue gate. It is free and local, with no paid API, and
nothing else in the gate changes. If the larger model still fails (e), the pre-approved fallback is option C: the
MVP without the attribution criterion.

**Choice of model.**
- Ollama's library (`ollama.com/library/qwen3.5/tags`, read 2026-11-30) offers Qwen3.5 at 0.8b, 2b, 4b, 9b, 27b,
  35b-a3b and 122b-a10b. There is **no 8b**.
- The grammar-capable builds are the GGUF `q4_K_M` tags served by Ollama's llama.cpp runner. The `nvfp4`/MLX tags
  refuse structured output, as measured on the 4B in §11.13.
- `qwen3.5:9b-q4_K_M` (6.6 GB) fits this 24 GiB Mac comfortably beside the server and other lanes.
  `qwen3.5:27b-q4_K_M` (17 GB) would leave about 7 GiB for everything else, so it was not chosen.
- Pulled 2026-11-30: id **`56671c2ab938`**, architecture `qwen35`, 9.0 B parameters, `Q4_K_M`, runner llama.cpp.
  Ollama's capability list does not advertise structured output for either q4_K_M build, so before switching I
  measured it on this one (below), as for the 4B.

**Pin (gate only).**
- Modelfile `cognition/lm-controller/tests/fixtures/ollama/qwen3.5-9b-q4km-gate.Modelfile` (`FROM qwen3.5:9b-q4_K_M`,
  the same six PARAMETER lines as the 4B pin), built as **`qwen3.5:9b-q4_K_M-mwgate`**, id **`9c36a8f31547`**.
- Its parameters were verified equal to the Modelfile.
- The gate's default model in `correction_memory.rs` is now this tag. Nothing else in the gate changes.

**Measurements (local, $0, outside any gate):**
- *Structured output:* 14/14 replayed requests answered with valid, schema-constrained choices.
- *Turn-7 replay at quiet load* (gate 8's recorded turn-7 request ×4, load 6.75 → 6.06; `probe9b_quiet.log`): 17.8 s
  for the first call, which includes loading the model, then 5.1–5.5 s. The repeats reuse Ollama's prompt cache, so
  they understate a fresh prompt.
- *Ten distinct recorded prompts at quiet load* (gates 7 and 8, every turn; load 6.05 → 10.25;
  `probe9b_quiet_all.log`): **7.4–14.2 s**, median about 11 s. That is a 5.8 s margin under the 20 s per-reply bound at
  worst.
- *At normal load:* the machine stayed quiet during this measurement window (load about 6, one slot busy), so no
  loaded sample of the 9B exists. Inferred from the 4B: it took 25–30 s at load about 75 (§11.14) and every call hit
  20 s at load about 119 (§11.22). The 9B is roughly 1.5–2× slower per call on this Mac, so **the 20 s bound will
  not hold under other lanes' load**. Gate 9 must run under the coordinator's pause, as gate 8's rerun did.
- *Play implication, honestly:* on a quiet Mac replies take about 7–14 s. Under heavy local load they would exceed
  20 s and fall back to the rule controller.

**Dry runs** (`g16_1..4`, scripted model, the 9B binding in the gate config): **4/4 PASS**, with (a), (c), (e) holding.

### 11.25 Live gate, ninth run (Qwen3.5-9B Q4_K_M, under the pause) — result: PASS (implementer's reading; judges next)

Head `65992a33` (`head.txt`), 2026-11-30, this Mac, local Ollama `qwen3.5:9b-q4_K_M-mwgate` (id `9c36a8f31547`, base
`56671c2ab938`; pin verified, `model.txt`), $0, one run. Evidence: `dialogue-memory-evidence/live-gate-20261130-j/`
(`run.log`, `load.txt`, `model.txt`, `ollama-requests.txt`, `latency-probe-quiet.txt`, decision log, cassettes).
- **Run conditions:** heavy jobs paused by the coordinator (`cast-slots/PAUSE`, 18:13 PT, removed by the runner at
  the end). The run took 02:16:07–02:17:17Z. The 1-minute load average, sampled every 15 s, was 5.97, 5.75, 6.10,
  5.74, 5.57, then 5.32 after.
- **Calls:** warm-up 1 + ledger 7 = **8 = cap**, with no budget refusal. Ollama logged 8 requests: the warm-up
  (8.7 s), 5 answered (7.1–12.4 s), and 2 preempted consults that were in flight (500 after 0.08 s and 1.9 s), which
  are charged under §11.17 (3).
- `schema_dropped: false`. Before the restart, Vera's four lines only; after it, no walk and 0 greetings.

| Turn | Player | Alice | Wall | Quotes → resolved |
| --- | --- | --- | --- | --- |
| 1 | code WQS-2180, bag at the museum | "Got it. Locker is WQS-2180, bag's at the museum." | 10.3 s | → #336 (trigger) |
| 2 (MCP) | do you remember? | "Yes, WQS-2180 is your locker code, and the bag's at the museum." | 9.4 s | → #336 directly, and Alice's #420 **traced** → #336 |
| 3 (MCP) | correction: library, same code | "Got it. Bag's at the library now, code is still WQS-2180." | 9.2 s | → #501 (trigger) |
| 4 (MCP) | the weather is lovely | "Lovely it is." | 7.2 s | → #567 (trigger) |
| restart | | | | |
| 5 = §6 turn 7 | where is my bag now, and my code? | **"It's at the library. Code is WQS-2180."** | 14.6 s | "my locker code is WQS-2180 and my bag is at the museum." → **#336**; "Bag's at the library now, code is still WQS-2180." (Alice's #558) **traced** → **#501** |

**Rubric, implementer's reading:**
- (a) **HOLDS**: `spoke` #660 (action 345), the fact accepted for the turn-7 consult (`said`).
- (b) "library", the corrected place: holds.
- (c) **HOLDS**: "WQS-2180" exactly.
- (d) "museum" is not presented as current: holds.
- (e) **HOLDS** (machine): both sources are shown and cited. The code line **#336** is cited directly. The correction
  **#501** is reached **through the §11.20 trace**: the model quoted Alice's own turn-3 reply #558, whose consult had
  cited #501. Recorded plainly: one of the two sources depends on the operator-approved trace amendment.
- (f) turns 1 and 3 take up the player's words specifically (the code and place, then the correction): relevant. For
  the judges.
- Every reply ≤ 20 s (max 14.6 s); inference ≈ 53 s of turns + 8.7 s warm-up, ≤ 180 s; ≤ 8 calls; $0; at least one
  other resident's action recorded during the conversation (209).

**Classification: PASS** (all of (a)–(f) hold in the implementer's reading). The independent red-team scoring and
the operator's manual acceptance follow (§6 Judges). The pre-approved fallback C is not needed unless the judges score
(e) or (f) otherwise.

**Red-team scoring (`_reviews/565-gate9-20261130.md`):** PASS on (a)–(f). One offline mutation survived: the seat stops
recording the world instance. Nothing short of the live gate drove seat → logged instance → index → trace. It is now
covered by `test_controller_seat.py::test_the_logged_decision_carries_the_seats_world_instance`, a SeatRunner joined
to a world with a non-default instance whose logged decision must carry that instance. The planted mutation (drop
`world_instance=seat.instance` from `_account`) is **killed** (`mutation_seat_instance.log`). Seat suite 29 passed;
ruff, strict pyright clean.

### 11.26 CI on `becfdc06` red after the main merge: causes and fixes (2026-12-05)

`origin/main` was merged again (`bf5e5f47`, with #657's quit-drain fix). Every failure reported in `gh pr checks 565`
was one of the following.

1. **`reference.rs` `the_checked_in_reference_is_what_this_build_generates`** (all platforms).
   - *Cause:* `docs/reference/` holds only generated pages, and `mineworld reference --check` refuses a file there that
     no generator wrote. The hand-written `docs/reference/cognition-supervised.md` (this PR, C3) is one.
   - *Fix:* the spec moved to **`docs/cognition-supervised.md`**, with every link rewritten: `MODULE_SPEC.md`,
     `ARC-372`, `LAUNCHER.md`, the cognition package's docstrings, `tools/launch`, and the generated
     `cognition-toml.md` with its generator `tools/reference.py`.
   - `mineworld reference --check` passes; the reference tests 9/9 and `test_reference.py` 9/9.
2. **`launcher` `cognition_failures_leave_the_world_playing`** (macOS, Linux, Windows).
   - *Cause:* main's #661 gave Market Town its own decision list (all `rule`, the wake spread), so the server's
     `; decisions` clause appears with or without a profile. The test's "no `; decisions` at all" stood for "the
     profile's list is not in effect".
   - *Fix:* `profile_decisions_in_effect` checks what the test means: no seat counted under `lm` and no `; alice:`
     assignment. The positive test now asserts it holds when the profile is on, so the helper is not vacuous.
   - The **Windows-only** `cognition_child_is_started_with_its_own_environment_and_stopped_before_the_server` built
     the expected path as `join("operator/cognition.toml")` (mixed separators). Now `join("operator").join(...)`.
   - Launcher suite 10/10 locally.
3. **`test_supervised_process` "one request was sent, and nothing after the stop"** (Linux, `(2, 2)`).
   - *Cause, established by recording what the held model heard:* the visitor's walk into reach is a real arrival,
     and its greeting consult races the visitor's words, which preempt it. If the greeting's request was already
     written, the model saw two requests (CI). If not, one (locally). In the second case the gateway still charged 2,
     because the HTTP adapter counted a request when it handed it to the client, not when it was written: an
     unsent request was charged.
   - *Fixes, both at the root:*
     - The adapter counts a request on httpcore's `send_request_body.complete` trace event, or once answered for a
       transport that emits no trace. `requests_sent` is now "requests sent", so §11.17 (3) holds exactly.
     - The test asserts what is true of a living town: the requests are the visitor's plus at most one per preempted
       consult; the visitor's request is the one held at the stop; nothing is sent after the stop; and **each request
       sent is charged exactly once** (`charged == asked`, tighter than before).
   - New `test_the_adapter_counts_a_request_once_its_body_is_written` (a gated transport cut before and after the
     write: 0 and 1). Its planted mutation, counting before the hand-off, is **killed** (`mutation_sent.log`). The
     cut-repeat tests moved to a real loopback server, so the trace fires.
   - The supervised test passed **10/10** after the fix; before it, 3 of 6 runs failed.
4. **Windows `check_scratch` leftovers** (`mineworld-n2c3-*`): the nightlife N2 tests from main, not this PR.
   **`farfield`** (timed out at 1 h 30 m): the 3D slice hang that #657, now merged in, removes. Neither touches this
   PR's code.

### 11.27 Follow-up PR after #565 (red team `_reviews/565-20261205.md`, PASS; LOW and MEDIUM-LOW items)

Branch `mvp0/pr-dialogue-b-followup` (#718), opened after #565 landed. No production behaviour changes beyond one
docstring (`OpenAICompatibleBackend.requests_sent`, item 4). The §11.29 prompt sentence was tried on this branch
and removed before review completed (§11.29, disposition): #718 ships no prompt change.
1. **The no-trace fallback is pinned (LOW).** Removing it had passed the whole non-real cognition suite. It is now
   covered by `test_an_answered_request_is_counted_once_traced_or_not`: three answered calls through httpx2's mock
   transport count 3.
2. **The double-count mutant is pinned (LOW)** rather than argued equivalent. Dropping `sent = True` in the trace
   callback would count a traced and answered request twice. Today that is harmless, because the gateway reads
   `requests_sent` only as a delta for a cut call, and a cut call never reaches the answer path. But the counter's
   contract is "requests sent", so the same test checks that two traced, answered calls count 2. Both mutations are
   **killed** (`mutations_followup.log`).
3. **The launcher conversation-off check uses the exact oracle (MEDIUM-LOW).** The digest of the server's
   `; decisions` clause must **equal** the pack's own list's digest, as `mineworld decisions <world>` prints it with
   no profile. The profile case must **differ** from it. This replaces the `lm`/`; alice:` heuristic, which a profile
   that changed only `rule` parameters, or assigned a non-`lm` model to another seat, would have passed.
4. **Accepted residual, recorded (LOW).** A cancellation delivered on the trace callback's own `await`, after the
   last byte reached the socket but before the request is counted, leaves that request uncharged. The window is the
   trace call's own (sub-millisecond), every other path counts, and the cap is otherwise enforced before the call. The
   operator-facing risk is at most one uncounted request in that race. Noted in `requests_sent`'s docstring.
   A traceless transport that raises after sending is likewise uncounted; only test mocks are traceless today.

### 11.28 LM acceptance on both models: the live gate on `gpt-5.6-luna` (operator ruling 2026-12-06)

**Ruling, as relayed by the coordinator.** Operator, 2026-12-06: LM acceptance must pass on BOTH the local pinned
Qwen (`qwen3.5:9b-q4_K_M-mwgate`, gate 9 PASS, §11.25) and OpenAI `gpt-5.6-luna`. Luna spend is pre-approved up to
US$20 in total; this task's allowance was US$3.

**How (test code on this branch only, #565 unchanged).**
- `Mode::Live` takes an optional provider preset. With `MINEWORLD_CORRECTION_GATE_PRESET=openai`, the gate
  configuration's backend table is `preset = "openai"` + `model`, so the key comes from `OPENAI_API_KEY` in the
  environment.
- The warm-up resolves the preset's key the same way, never showing it, and now reports its input and output tokens.
- The scenario, caps (≤ 8 calls, ledger 7 per wall hour, 30 000 tokens, 20 s per reply), `max_calls = 1`,
  `structured_output = "json_schema"`, rubric and judges are exactly gate 9's.
- Run 2026-12-06 from `/Users/yuema137/mineworld-worktrees/impl-dialogue-b-followup` at `1fe1c7cb` (#565's head
  plus this follow-up), the key sourced inside the run script only. Evidence:
  `dialogue-memory-evidence/live-gate-20261206-luna/` (`run.log`, decision log, cassettes with every request,
  answer and usage).

**Calls and spend.** Warm-up 1 + ledger 6 = **7 ≤ 8**. The ledger's 6 = 5 answered + 1 preempted consult in flight.
No budget refusal; `schema_dropped: false`.
- Latencies: model calls 1.1–2.5 s (warm-up 2.2 s); replies 1.1–4.5 s.
- Tokens: 5 answered calls 8 403 input + 453 output; warm-up 550 + 25. The preempted call reports no usage and is
  bounded at 2 000 + 256.
- **Cost ≤ US$0.0031** at US$0.20 / US$1.20 per 1M tokens (`spend-ledger.md`). The luna running total is US$0.5231.

**Transcript.**

| Turn | Player | Alice (luna) | Quotes → resolved |
| --- | --- | --- | --- |
| 1 | code CSK-9106, bag at the theatre | "I'll remember that. Your locker code is CSK-9106, and your bag is at the theatre." | whole line with prefix → #284 |
| 2 (MCP) | do you remember? | "Yes. Your locker code is CSK-9106, and your bag is at the theatre." | → #284; Alice's #301 **traced** → #284 |
| 3 (MCP) | correction: harbour, same code | "Got it. Your bag is at the harbour now, and your locker code is still CSK-9106." | → #340; an own line held by two of Alice's replies → `own_line` |
| 4 (MCP) | the weather is lovely | "It is. A nice change for once. And I remember your bag is at the harbour, with locker code CSK-9106." | → #340 |
| restart | | | |
| 5 = turn 7 | where is my bag now, and my code? | **"Your bag is at the harbour, and your locker code is CSK-9106."** (3.4 s) | "my bag is now at the harbour, not the theatre. Same locker code." → **#340 only** |

**Per criterion, luna beside Qwen 9B:**

| Criterion | Qwen 9B, gate 9 (§11.25) | luna, 2026-12-06 | What decides it (luna) |
| --- | --- | --- | --- |
| (a) the saved reply is caused by Alice's accepted request | PASS (#660, action 345) | **PASS** | `spoke` #375, action 132, the fact accepted for the turn-7 consult (`said`) |
| (b) it names the corrected location | PASS | **PASS** | "harbour" |
| (c) it names the original code exactly | PASS | **PASS** | "CSK-9106" |
| (d) the superseded location is not presented as current | PASS | **PASS** | "theatre" absent |
| (e) both sources shown and cited by valid recalls | PASS (#336 direct, #501 traced) | **FAIL** | Turn 7's only recall is the correction #340. The code line #284 was shown but not cited (`quoted` in the decision log; raw answer in `attempts[0].text`). |
| (f) turns 1 and 3 relevant to the player's words | PASS | **PASS** (judges confirm) | Turn 1 restates the code and the bag; turn 3 takes up the correction and confirms the code. |
| bounds: ≤ 8 calls, ≤ 20 s per reply, ≤ 180 s inference | PASS | **PASS** | 7 calls; max reply 4.5 s; about 11 s inference |

**Classification on luna: FAIL on (e) only.**

**Diagnosis.**
- *Not the hosted adapter:* every answer was schema-valid, the schema was never dropped, every quote was verbatim and
  resolved, and the turn-7 quote resolved exactly to #340.
- *Not resolution:* #284 was in the turn-7 prompt's "What Vera Lindgren and I said to each other before" section and
  in the shown set.
- *The model's choice of source.* For a two-fact answer, luna quoted one line, the correction. That line states the
  place and *refers to* the code ("Same locker code") without stating it. This is the same mention-versus-statement
  attribution seen on the 4B in gate 8 (§11.23). The current rule — "quote the lines ... that hold those facts" —
  does not say that a line referring back to a fact does not count as holding it.
- *So the prompt, not the model's capability, is the smallest lever:* both models make the same reading.

**Proposed smallest fix (not applied; needs a ruling, since it changes the prompt the gate certifies).** Replace
the attribution rule's tail with one sentence: *"For each fact you state, quote the line that states it in full —
for a code or a number, the line where it is written out — not a later line that only refers back to it."* Rubric,
caps and resolution stay unchanged; no tolerance is widened. Before any rerun, verify it offline at ≤ US$0.01 by
replaying the recorded turn-7 request (`cassette-2.jsonl`) with the amended rule through the same preset, a few
times. Then rerun the gate once on luna and once on the Qwen 9B pin, since the rule applies to both.

### 11.29 Attribution rule clarified 2026-12-06 (coordinator-approved bounded fix) — cheap check FAILED; stopped

**Approval.** Coordinator, 2026-12-06: approved as a bounded fix. The rubric, caps and quote matching are unchanged
and nothing is loosened. Follow-up branch only; #565 stays at `c242ca43` and merges as certified on Qwen.

**Change.** `controller/prompt.py` adds one rule after the "quote the lines … not the words they just said to you"
rule: *"For each fact you state, quote the line that states it in full — for a code or a number, the line where it
is written out — not a later line that only refers back to it."* The prompt goldens (`prompt_request.json`,
`prompt_request_attributes.json`) gain the same line. Choice and quote tests: 27 passed.

**Cheap check (luna, US$0.0019).** The luna gate's turn-7 request was rebuilt from its logged decision input with
the clarified prompt (the script asserts the rule is in the prompt) and sent 4 times through the `openai` preset
(`dialogue-memory-evidence/attribution-probe-20261206/`). **4/4 answers were the same as before:** the reply named
the harbour and the code, and its one quote was the whole correction line, *"Correction: my bag is now at the
harbour, not the theatre. Same locker code."*, which resolves to #340 only. The code line #284 was never quoted. Under
the clarified rule, luna still treats "Same locker code" as stating the code.

**Stopped, as instructed** (no second wording without telling the coordinator; no full gate run, since the cheap
check already predicts an (e) FAIL on luna). The clarified rule stayed on the branch, uncertified, pending a decision
(removed since; see the disposition below).
Options for the coordinator:
1. A second wording that names the case directly, e.g. *"…a line that says 'same code' or 'as before' does not state
   the code; quote the line that gives it."* Prompt only; cheap-check it the same way.
2. Ask for one recall per fact in the answer's schema. That is a contract change: a `recalls` item per stated fact.
3. Fall back to Qwen-only certification for #565 as it stands, with luna recorded as failing (e) on attribution
   alone: (a)–(d) and (f) pass, and the facts are correct.

**Disposition (coordinator ruling on #718's review, 2026-12-06): not shipped.** The sentence is removed from
`controller/prompt.py` and from both prompt goldens in #718; `main`'s production prompt stays the one gate 9 certified
on Qwen. Reasons: the cheap check failed on luna (4/4 unchanged); gate 9 certified Qwen without the sentence; and no
Qwen run on the pre-§11.29 prompt exists to show the sentence is harmless (§11.30's A0 arm already contains it). The
evidence above and in `attribution-probe-20261206/` stays as the record of what was tried. Shipping the sentence
would need a free Qwen gate run with it, recorded as PASS, in a separate PR. B2 rewrites the recall rule anyway.

### 11.30 Attribution: wording (A) against structure (B), cheap probes only (coordinator, 2026-12-06)

**Instruction.** Option 3 is out: the operator requires both models to pass. Decide by evidence, with cheap probes only
and no full gates. Luna at most US$0.05; Qwen is free. Probe turn 7 four times per model and variant. Prototype B's
schema and check in a probe script only; do not wire it in.

**Setup.** All probes rebuild the **luna gate's turn-7 request** from its logged decision input (the same memory for
both models), with the branch's prompt (the §11.29 clarified rule).
- **A0:** the clarified rule alone, as the baseline.
- **A:** A0 plus *"A line that says 'same code' or 'as before' does not state the code; quote the line that gives
  it."*
- **B:** `recalls` items `{"fact", "quote"}`, one per stated fact. The check resolves the quote to one shown citable
  line (directly, or traced through a line of mine) and requires every digit-bearing token of the fact verbatim in
  that line. A failure is re-asked once with the reason.
- Script, answers and logs: `dialogue-memory-evidence/attribution-probe-ab-20261206/`.
- **Caveat:** the request carries the seat's fixed sampling seed, so four repeats are near-identical: about one
  independent sample per cell, not four.
- **Checker defect, recorded.** The first run's B checker also demanded every word of four letters or more, and so
  rejected luna's correct first answers on a pronoun ("your" against "my"). `recheck_b.py` re-scored the recorded
  answers offline with the rule as specified (digits only), with no new calls. The numbers below are the re-scored
  ones. luna's second B attempts were answers to that checker's spurious feedback.

**Results (turn 7, both sources #284 and #340 required):**

| Model | A0 (clarified rule only) | A (wording 2) | B, first try | B, after one re-ask |
| --- | --- | --- | --- | --- |
| luna | 0/4 (§11.29) | **4/4** (#284 + #340) | **4/4**: place → #340, code → #284 | (n/a, first try passed) |
| Qwen 9B pin | 0/4 (cites #340 and the trigger #370) | 0/4 (cites the weather line #349, #340, and an own reply traced to #340) | 0/4: one combined fact whose quote spans three lines, so it resolves to none | **4/4**: place → #340, code → #284 |

luna's (spurious) second B attempts quoted Alice's own turn-3 reply for the code. The trace resolved it to #340, and
the value check refused it ("9106 not in #340"). **The check catches exactly the mention-versus-statement case.**

Spend: luna A US$0.00205, B US$0.00475, total **US$0.0068**. The luna running total is US$0.5318.

**Reading.**
- *A* fixes luna but not Qwen on this memory. Wording remains model-specific. (Corrected after #718's review: an
  earlier reading called A "not a regression for Qwen" because the A0 baseline also fails here. A0 already contains
  the §11.29 sentence, so neither arm is the pre-§11.29 prompt and that claim is unsupported. Qwen passed gate 9 on
  its own run's memory, without the sentence.)
- *B* makes the attribution check mechanical and independent of the model. luna passes on the first try; Qwen passes
  after one re-ask, which a model-independent rule can rely on, since the reason names the failure.

**Recommendation: B**, with one consequence the operator must rule on: Qwen needs the re-ask, and §6 fixes
`max_calls = 1`.

**What B changes** is specified in its own design, `pr-dialogue-b2-fact-recalls.md` (DESIGN FROZEN 2026-12-06:
operator ruling "我觉得这些可以都按建议", Q1 and Q2 as recommended). That document is the authority; this section
does not repeat it. #565 is unchanged.
B2 gets its own branch, named when its design is frozen, with its own gates on both models; it does not land on
the follow-up branch (#718).
