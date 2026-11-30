# PR ON-b — Brief rounds in the onboarding harness: a real agent builds a world from a brief, and the harness checks it

**Lifecycle:** `DESIGN FROZEN 2026-11-29 (operator approved in the primary session: every question answered as recommended)` (operator, 2026-11-29: "几个问题都按照你的推荐来就行了"). History: freeze-ready 2026-11-28 after the red team's FREEZE-AFTER-FIXES review,
`_reviews/design-on-b.md`, F1–F10 applied; re-review `_reviews/on-c1-b-rereview.md`, B-1–B-10 applied.
Implementation requires a fresh execution session. Nothing here authorizes a real agent round: those are ON-g's, started and attended by the operator.
**Parent:** [`step-01-brief-to-playable-world.md`](step-01-brief-to-playable-world.md). It implements §6 rank 3 (ON-b),
§8 (A1–A9) and §8.1, and depends on QON-5, QON-7 and QON-8. **Base:** `origin/main @ af39d717`.
**Branch:** `docs/pr-design-on-b-brief-harness`.
**Depends on:** ON-a (merged: `docs/onboarding/`, the three briefs). It does not need ON-c. Until ON-c1 (#586)
merges, the 2D/3D join of a new world is recorded as `NOT YET DRAWN` with the client's refusal line, never as a pass
(INV-ON-6).
**Binding parents:** `tools/onboarding/PROTOCOL.md` (the harness's only authority, amended in C0); step INV-ON-1…6;
QS25-3 (≤ 80 turns, ≤ 3 600 s, `--max-budget-usd` ≤ 5); INV-S25-6/7 (no model in CI); R-LOAD-1; `CLAUDE.md` §4 item 8
(integration over unit count).

---

## 0. The answer in brief

1. **What exists.** `tools/onboarding` already runs one real agent round (Claude Code only, `claude -p`, the operator's
   login, no key). The round runs in a sandbox: the agent gets read-only guide and reference, the `mineworld` command
   as the only Bash command, and writes only to `work/`. The harness then scores the world with model-free checks
   S1–S8 and P1, and audits the transcript (void, stuck, gaps, guesses). The rounds are fixed to the guide exercises
   ON-1/2/3.
2. **What ON-b adds.**
   - **Brief rounds BR-1/2/3:** the agent gets the brief text with its "Expected outcome" note stripped, plus
     `ONBOARDING.md` and `BRIEF.md`.
   - **Post-round checks** for step §8 A1–A9, run by the harness after the agent exits, outside the sandbox, model-free:
     - validate;
     - a 14-day headless run with every place entered;
     - the brief's must-state rubric;
     - server with `--save` plus a scripted model-free MCP seat with ≥ 1 accepted action;
     - stop/restart on the same save with people where they were, plus `replay` and `inspect`;
     - the 2D scripted drive (or `NOT YET DRAWN` with the refusal);
     - elapsed time by phase;
     - manual interventions;
     - gap classification read from `brief.md`.
   - **A Codex CLI runner**, `codex-allowlist`, reported and not gating until its escape test shows it is as strict
     as Claude's (QON-7).
   - **A rounds ledger** with every A-column.
3. **Never in CI.** CI runs the new checks against fake-agent fixtures (real binary, no model). Real rounds are ON-g:
   at most 3 per agent CLI per milestone, attended, one at a time, on the operator's subscription logins ($0 metered).
   The operator confirms the vendor terms (step §8.1) before the first round.
4. **Recording.**
   - Each round writes `summary.json` (schema 2: A1–A9) and `report.md` into an evidence folder outside the
     repository.
   - The repository gets one row per round in `.structured-coding/plans/onboarding/rounds.md`, with transcript and
     evidence SHA-256.
   - The progress page shows the latest row per brief.
   - Manual interventions are entered by the operator with `record.py` after the round. A row without them is
     incomplete, never zero by default.

---

## 1. Requirement

- **Step §6 rank 3, ON-b:** BR-1/2/3 rounds; rubric fields from M1–M8; new checks: restart (save, kill, resume,
  `replay`), a server plus a scripted model-free MCP seat acting, elapsed wall time, manual-intervention count and
  gap classification. The allowed set adds `docs/onboarding/`.
- **Step §8 (A1–A9),** per round:
  - A1 artifacts plus `brief.md`;
  - A2 validate;
  - A3 14-day run (exit 0, faults 0, no rejected, every place entered);
  - A4 must-state items honoured (brief rubric, never the agent's claims);
  - A5 server `--save`, scripted MCP seat ≥ 1 accepted, 2D scripted drive enters the world, 3D once ON-c lands;
  - A6 stop/restart on the same save with people in the same places, `replay`;
  - A7 elapsed time;
  - A8 manual interventions (a rounds-ledger column);
  - A9 gap classification.
- **QON-5:** BR-1 gates as a played world. BR-2 gates as a declared slice, played and as a 365-day headless run. BR-3
  is reported only, and must classify driving as **real product gap**.
- **QON-7:** subscription logins (Claude Code, Codex CLI), $0 incremental; bounded and attended; a Codex round is
  reported, not gating, until an equally strict allowlist is shown; a rate-limit hit is `INCONCLUSIVE` and not retried.
- **Coordinator dispatch (2026-11-28):** extend the harness to run the three briefs end to end and check validate,
  headless run, 2D/3D join, persistence and restart, MCP play, elapsed time, intervention count, and how results are
  recorded.

---

## 2. Audit (origin/main @ af39d717)

### 2.1 The harness today

| Fact | Where |
| --- | --- |
| PROTOCOL.md is the sole authority for allowed set, preamble, rubrics, audit, void, budget, ledger | `tools/onboarding/PROTOCOL.md:3-7` |
| Sandbox = `guide/` (English), `reference/`, `bin/mineworld`, `entities/modern-goods`, empty `work/`; symlinks refused; files naming the repo path refused. **No `docs/onboarding/`, no clients** | `PROTOCOL.md:28-47`; `assemble.py:22, 50-95` |
| Claude command: `claude -p … --safe-mode --strict-mcp-config --setting-sources "" --permission-mode dontAsk --tools Bash,Read,Write,Edit,Glob,Grep --disallowedTools WebFetch,WebSearch,Agent,Task --no-session-persistence --output-format stream-json --max-turns T --max-budget-usd B`; allowlist `Bash(mineworld)`/`Bash(mineworld *)`, Read in the sandbox, Write/Edit in `work/`; verified on Claude Code 2.1.302 | `PROTOCOL.md:57-119`; `run.py:114-146` |
| Environment allowlist: no API key or token; uses the operator's login; `run.py` never reads a credential. Only `claude-allowlist` and the fake agent are accepted; bypass words refused | `PROTOCOL.md:104-113`; `run.py:166-190` |
| Guard: exit 126 for a cwd or a path-like argument outside the sandbox, or a non-loopback `--listen` | `guard.py:21-74` |
| Ceilings: refuses under `CI`, without `--agent-command`/`--budget`; budget ≤ 5, turns 1…80, 3 600 s, one round at a time, load recorded | `PROTOCOL.md:227-229`; `run.py:33-71, 260-273` |
| `--instructions` ∈ {ON-1, ON-2, ON-3}; `worlds_in` globs only `work/*/world.yaml` (ONBOARDING §3 teaches `worlds/<id>`) | `run.py:207-208, 314-321` |
| Scorer S1 validate, S2 headless days/faults, S3 places by word, S4 people/seats, S5 market, S6 LM seats without provider, S7 live (optional), S8 no `rejected`, P1 `packs resolve`; a missing feature fails as `product gap:` | `PROTOCOL.md:168-187`; `score.py` |
| Audit: void (web, path outside), stuck (`work/STATUS` ≠ DONE), refusals, gaps from `work/GAPS.txt`, guess phrases, unknown fields; exit 3/1/0 | `PROTOCOL.md:191-211`; `audit.py` |
| `summary.json`: instructions, agent, model, command, exit, `wall_s` (agent process only), load, turns, cost, denied, transcript SHA, worlds+checks, void, stuck, blocked. **No interventions; no per-phase time** | `run.py:283-305` |
| Ledger: PR 25f's section, columns round/commit/agent/instructions/S1–S7/void/stuck/turns/cost/load/SHA | `PROTOCOL.md:258-264`; `mvp0/step-25-creator-docs.md` §20.3 |
| Preamble tells the agent to write gaps to `work/GAPS.txt`, which conflicts with INV-ON-3 (gaps live in `brief.md` "Gaps") | `instructions/preamble.txt` |
| CI: ruff, pyright strict, `pytest tools/onboarding` (`-m "not real_binary"` where no binary) | `scripts/ci_layer.py:324-328, 374, 417` |

### 2.2 Checks that already exist and can be reused

| Need | Existing piece | Fit |
| --- | --- | --- |
| A2, A3 (part) | S1, S2, S8 | as is |
| A3 every place entered | none | **new** check over the run's save |
| A6 | `mineworld run --save` resumes a killed run; `replay <world> --save` (byte for byte); `inspect <save>` (every fact has a cause) | as is, driven by a new check |
| A5 MCP seat | `clients/agent/tests/realserver.py` `Server(world, *flags)` (real binary, absolute world path, grants, `/status`); `agent_session.py` helpers `one_call`, `until_answered`; the official MCP client over stdio | reuse for a **generic** seat (the recorded session is Corner-Shop-specific) |
| A5 2D | `./mineworld-2d --drive=walk` (enters a place through doorways; `EVIDENCE {"entered":…}`; non-zero on failure). It hosts only a world under the checkout, and the client needs a far field (#585) | blocked for new worlds until ON-c1 (#586); recorded `NOT YET DRAWN` |
| A5 3D | `./mineworld-slice --server … --world-key …` | same far-field block |

### 2.3 Docs the agent reads

- `ONBOARDING.md` §3 (create, validate, run, host, `brief.md`), §5 (server, restart, MCP seat, "not yet drawn" plus
  refusal, never `--presentation=none`), §6 (gap classes), §7 (`brief.md` sections).
- `BRIEF.md`.
- Each brief ends with "Expected outcome on this build (… not part of the brief)". Step §5 says the scored agent gets
  the brief **without** that note.
- `ONBOARDING.md` links `../../clients/2d/README.md` and plan files, which would be dead inside the sandbox.

### 2.4 Vendor terms (step §8.1)

- **Claude:** `claude -p` only for operator-attended, bounded rounds. The operator confirms before the first round.
  Fallback: the operator types into an interactive session, and the transcript comes from the session log.
- **Codex:** Codex CLI is the vendor's own client.
- No `codex exec` flags are verified anywhere in the repository (`docs/MVP_STATUS.md:112` waits on `codex exec --help`).

---

## 3. Design

### 3.1 A brief round

```text
python3 tools/onboarding/run.py --brief BR-1|BR-2|BR-3 --agent-command claude-allowlist|codex-allowlist \
    --budget USD --out EVIDENCE [--model M] [--max-turns T]
```

- `--brief` and `--instructions` are mutually exclusive. ON-1/2/3 are unchanged.
- **Prompt** = `instructions/preamble-brief.txt` + the brief file's text up to its
  `## Expected outcome on this build` heading. If the heading is missing, the round is refused. Stripping is tested.
- **Sandbox** adds `onboarding/ONBOARDING.md` and `onboarding/BRIEF.md`. It does not add `briefs/`: the agent must not
  read another brief's note. Dead links are left as text; the guard already blocks reading outside.
- **Preamble (brief):**
  - build the world under `work/worlds/<id>`;
  - write `work/worlds/<id>/brief.md` with ONBOARDING §7's sections;
  - record gaps there with a class (INV-ON-3); there is no `GAPS.txt` for brief rounds, and the audit reads gaps from
    `brief.md` "Gaps";
  - keep saves under `work/saves/`;
  - write `work/STATUS` `DONE` when finished;
  - **hosting and playing are the harness's job** (red team F6): the agent may run `mineworld run --headless` and
    `validate`, but must not start `mineworld server`, open a client or join through MCP. The harness does those
    after the round (§3.2). ONBOARDING §5's hosting steps are for a user's own agent, not a scored round. The guard
    also refuses `mineworld server` in brief rounds (exit 126, B-10), so a server cannot hold the agent's turn until
    the wall-clock limit.
- `worlds_in` finds `work/*/world.yaml` and `work/worlds/*/world.yaml`. A brief round must hold **exactly one** world,
  or A1 fails and names what was found.
- **Diff confinement (INV-ON-1; red team F1).** Detected by a **manifest diff**, not by parsing the transcript:
  `run.py` records path + SHA-256 of every file in the sandbox before the round and again after it. The **allowed
  write set** is:
  - `work/worlds/<id>/**`: the World Pack and `brief.md`;
  - `work/worlds/<id>-look/**`: the world-local Presentation Pack, "beside the world". ON-a's `ONBOARDING.md` §5 is
    amended to name this exact place (a bounded docs fix in C0);
  - `work/entities/**`: Entity Pack data, if the brief needs one;
  - `work/saves/**`: scratch saves, which are not copied into the checked world;
  - `work/STATUS`.

  Any other created, changed or deleted file (in `guide/`, `reference/`, `bin/`, `onboarding/`, or elsewhere under
  `work/`) makes the round **void**, and the report names it. A change the transcript's tool-call write events do not
  explain is flagged as a possible out-of-band edit, which means a possible intervention (F9).

### 3.2 Post-round checks (A1–A9)

The checks run after the agent exits, on a **copy** of `work/worlds/<id>` (and `<id>-look` if present) in the
evidence folder. **Integrity rules (red team F2):**

- **Trusted binary.** The checks use the `mineworld` (and `mineworld-agent`) built at the round's recorded commit,
  from outside the sandbox. The sandbox's own `bin/real/mineworld` is hashed before and after the round; a mismatch
  makes the round void.
- **Trusted criteria.** Rubrics, check code and seat code are read from the repository at the recorded commit, never
  from the sandbox. The rubric file's SHA-256 goes into the ledger, so the criteria are provably fixed before the
  round.
- **Scrubbed environment.** Every check subprocess runs under an allowlisted environment with no credential
  variables: `run.AGENT_ENVIRONMENT`, minus anything not needed. A CI test plants `OPENAI_API_KEY`/`ANTHROPIC_API_KEY`
  in the parent environment, checks a world with an `lm` seat, and asserts that no provider is attempted (the server
  log shows the rule fallback). "Model-free" is enforced, not just reviewed. No LM is ever used as a judge.
- **Pinned seeds.** Every check names `--seed 1` and records it. The real agent's round itself cannot be re-run
  identically, so its evidence is the hashed transcript, not a re-run.

They are model-free (`--headless`, no `lm` provider: S6 already guarantees LM seats fall back).
Each check has a verdict `PASS | FAIL | NOT YET DRAWN | NOT RUN`, with evidence lines. `NOT YET DRAWN` is used only
for a client refusing a missing far field, quoting the refusal.

| Row | Check | How |
| --- | --- | --- |
| A1 | artifacts | exactly one world; `brief.md` with the four §7 sections; the world and `brief.md` copied to evidence |
| A2 | validate | S1 |
| A3 | 14-day run | S2 (`--days 14`, `--save`), S8; **new R3:** every declared place is the destination of at least one arrival fact in the save. It reads the save with `mineworld inspect --save … ` (exact output fields **verify** in C2; fall back to `perceived` export if inspect does not list arrivals). **Stop rule (F5):** if no public CLI output exposes arrivals, C2 stops and reports; no harness-private parsing of save internals |
| A4 | brief rubric | `rubrics/BR-n.toml` scored by `score.py` (§3.3), from the brief's must-state items only |
| A5a | server + MCP seat | `mineworld server <world> --save S --grant <seat>` via `realserver.Server`; a **generic seat** (`tools/onboarding/seat.py`, runs under `uv run` in the repository, not in the sandbox): join through the real adapter (`mineworld-agent mcp`, stdio, official MCP client), observe, submit the first complete offered affordance, wait until answered; PASS iff ≥ 1 `accepted`. The seat is chosen as the world's first seat no `lm` controller holds |
| A5b | 2D | `mineworld-2d --server … --invite … --seat <seat> --world-key=<id> --drive=walk`; PASS iff `drive complete: PASS`. Until ON-c1: the client refuses `FAR_FIELD_MISSING`/`…_UNKNOWN` → `NOT YET DRAWN` + refusal line. **Pack-usage rule (B-4):** if `work/worlds/<id>-look/2D` (or `/3D` for A5c) holds only `pack.yaml`, `manifest.yaml`, `far_field/` and `SETTING.md` (ON-c1's output), it is passed as `--far-field=`; if it is a full Presentation Pack (it passes `packs validate` and holds more than a far field), it is passed as `--presentation=`; otherwise, or with no `<id>-look`, the client's refusal is recorded `NOT YET DRAWN` |
| A5c | 3D | `mineworld-slice --server … --world-key=<id> --probe-join` (or the slice's join probe, **verify** in C2; if the slice has no non-interactive join probe, C2 stops and reports rather than adding one); same `NOT YET DRAWN` rule |
| A6 | restart | Two variants (F5). **Graceful:** the A5a server is stopped by stdin EOF (`--stop-on-stdin-eof`) after the seat's action. **Kill:** a second server on a copy of the save is killed (SIGKILL; `TerminateProcess` on Windows) mid-run, as the step's "save, kill, resume" says. In both, the comparison is made **offline, with no clock running** (B-5): positions at the last persisted revision N are read from the save with `mineworld biography`/`inspect` before restart; after restart, the first observation must agree with them for every person whose position no fact after N explains. `mineworld server` has no pause, so a person who moved is accepted only if a `moved`/`arrived` fact after N accounts for it. **Stop rule:** if no public CLI output gives positions at a revision, C2 stops and reports. Then `mineworld replay <world> --save S` exit 0 and `mineworld inspect S` exit 0 |
| A7 | elapsed | The A7 column is **prompt → first playable world**, read (pending Q-OB-16) as the agent's wall time plus A5a's own time, up to the first accepted action (the step's §8 definition; F6). `summary.json` `times` also keeps the agent's wall time, each check, the round total, and `started_at`/`ended_at` UTC |
| A8 | interventions | §3.5 |
| A9 | gaps | every bullet under `brief.md` "Gaps" has a class from ONBOARDING §6; BR-3 must include driving as `real product gap` (QON-5); a gap the rubric shows is honoured is flagged "claimed gap but present"; the reviewer confirms in the ledger |

**Check time budget (F6).** The checks have their own ceiling, separate from the agent's 3 600 s: **7 200 s per
round**, enforced by a hard timeout that kills the process tree, not by a prediction.

**BR-2's 365-day run (QON-5):** an extra A3 variant, `--days 365`, recorded with its wall time and inside the check
ceiling. If it times out it is `FAIL (time)` with the day reached, never shortened silently. BR-2 cannot gate without
it. The ceiling and this rule are pending Q-OB-11; C2 measures a 365-day run on a BR-2-sized world first.

### 3.3 Rubrics

`rubrics/BR-1.toml` … `BR-3.toml`, in today's format plus two fields:

- `[people] min/max` (ranges, because briefs say "about 25");
- `[seats] lm = ["marco"]`-style named seats.

Each value cites the brief line it comes from (a comment). The rubric covers must-state items only (M1–M8 of
`BRIEF.md`), never the "Expected outcome" note. A rubric item that depends on a missing feature fails as
`product gap:` (existing rule).

### 3.4 Codex runner (`codex-allowlist`)

- Built only from `codex exec --help` and the vendor's docs, read at implementation (**verify**; nothing verified
  today). It needs:
  - a read-only sandbox outside `work/`;
  - no network;
  - no approval bypass;
  - JSON event output for the transcript;
  - a turn bound, **and** the harness's own wall-clock kill: `WALL_SECONDS` kills the whole process tree for both
    runners (F4). Today `subprocess.run(timeout=WALL_SECONDS)` (`run.py:262-272`) kills only the direct child; C1
    starts the agent in its own process group (POSIX: `start_new_session`, then `killpg`; Windows: a job object
    that kills on close) (B-6);
  - whether a cost or usage bound exists, recorded in C3. If none exists, the Codex round's spend guarantee rests
    on the subscription auth check (§3.7), and the ledger says so.
- `run.py` maps the same environment allowlist and refuses bypass words.
- `escape_test.py` gains `--agent-command`. A Codex round counts toward gating only after its escape test passes and
  the operator accepts it (QON-7). Until then the ledger marks it "reported".
- If `codex exec` cannot meet the list (for example, no way to forbid network), C3 stops and reports. Codex rounds
  then run in the operator-typed fallback, with interventions counted.

### 3.5 Manual interventions (A8)

Definition (PROTOCOL §1, new): an operator action after the round starts that changes what the agent does or has:

- typing a message beyond the prompt;
- approving a denied tool;
- restarting the agent;
- editing a file in `work/`;
- fixing the environment.

A `claude -p` round has none by construction unless it is restarted. The fallback (operator typing) counts each typed
message.

```text
python3 tools/onboarding/record.py EVIDENCE --interventions N --note "…" [--reviewer-gaps "agree|<disagreement>"]
```

This writes `interventions.json` and fills `summary.json`'s `interventions`. `ledger` refuses to render a row while it
is `null`. A non-zero count needs a note per intervention.

**Reviewer verdict on gaps (F8).** `report.md` ends with a reviewer checklist for faked capabilities (INV-ON-3,
ONBOARDING §6): teleporting doors; a rule placed in a client; an action named as something it is not; a person file
posing as a machine; a gap claimed but present. `record.py --reviewer-gaps agree|disagree:<why>` fills the A9
sub-verdict, and `ledger` refuses a row without it, as it does for interventions.

### 3.6 Recording

- **Evidence folder** (outside the repository, for example `mineworld-worktrees/_evidence/onboarding/<round-id>/`):
  - `prompt.txt`, `transcript.jsonl`, `settings.json`;
  - `work/` copy and checks' logs;
  - `summary.json` (schema 2), `report.md`, `interventions.json`.
  - Transcripts can hold personal paths and stay out of Git.
  - **Retention (F10):** the folder is kept until the milestone's acceptance is recorded, and backed up with the
    operator's `_evidence` backup. The ledger's SHA-256 lets a restored copy be checked.
- **Ledger** `.structured-coding/plans/onboarding/rounds.md` (tracked; ON-g owns its rows; ON-b creates it with the
  header and a dry-run row). Columns:

  ```text
  | round | date | milestone | brief | rerun-of | commit | agent CLI + version | model (resolved id) | auth mode |
  | rubric SHA-256 | A1 | A2 | A3 | A4 | A5a | A5b | A5c | A6 | A7 (agent + A5a) | A8 | A9 | A9 reviewer | void |
  | stuck | turns | cost (CLI-reported) | load before→after | transcript SHA-256 | evidence SHA-256 |
  ```

  `python3 tools/onboarding/run.py ledger EVIDENCE` prints the row; the operator or coordinator pastes it.
  PROTOCOL §10 points ON-x rounds to 25f's ledger (unchanged) and BR rounds here.
- **Progress page:** the latest row per brief, with A5b/A5c shown as `not yet drawn` until ON-c (coordinator updates
  it; not this PR).

### 3.7 Spending and round caps, enforced in code (red team F4)

- **Auth mode.** Before every real round, `run.py` runs the CLI's own login-status command, read-only: `claude`'s
  status/doctor and `codex login status`, exact commands **verified** in C1/C3. It never reads a credential file. It
  records the output in `summary.json`. It **refuses** unless that output shows a subscription login (not an API key
  or Console billing) and the operator passes `--auth-confirmed`. $0 is checked, not assumed.
- **Round caps (B-3).** `run.py --brief` requires `--milestone <id>`. When a round **starts**, `run.py` appends one
  line (UTC time, milestone, CLI, brief, round id, `rerun-of`) to an append-only round log,
  `mineworld-worktrees/_evidence/onboarding/rounds.log`, before the agent starts. It counts that log, not the
  hand-pasted ledger, per agent CLI per milestone, **whatever the model or CLI version**. It refuses a fourth round
  (QON-7), and a rerun beyond one per brief, unless given `--rerun-of <round> --fix <commit>`. A model or version
  change does not reset the count.
- **Auth fallback (B-9).** If a CLI has no read-only status command that tells a subscription login from API billing,
  C1 (Claude) or C3 (Codex) records that, and the check falls back to the operator's `--auth-confirmed` attestation,
  stored with the recorded status output. `run.py` never refuses forever for lack of a status command.
- **Rate limits.** A rate-limit hit is detected from the CLI's own result event or exit code (the `result` event's
  `subtype`/error for Claude; the Codex event, verified in C3). It is recorded `INCONCLUSIVE`, and `run.py` does not
  retry.
- **Platforms (F6).** ON-g's real rounds run on macOS (and Linux if the operator has a login there). Windows real
  rounds are reported as not run (PROTOCOL: the Windows operator path is untested).

### 3.8 Leak of graded answers (red team F3)

The sandbox includes `ONBOARDING.md` and `BRIEF.md`. They hold graded answers (re-review B-1):

1. `ONBOARDING.md` §6: "driving a car on a road" (real product gap) and "a 40-minute walk, not a drive" (stand-in).
   That is BR-3's answer (QON-5).
2. `ONBOARDING.md:111`: "booking a hotel room" as a real product gap. That is BR-1's graded gap
   (`briefs/seaside-resort.md:39`).
3. `BRIEF.md:79`: mountain-village "a required capability that does not exist yet (driving), reported as a gap".
   That is BR-3's A9 answer, verbatim.

Fix (C0, a bounded ON-a docs edit, pending Q-OB-14):
- §6's examples become ones no example brief asks for (for example "riding a cable car", "a hot-air balloon flight";
  not swimming or room booking, which BR-1 asks for).
- `BRIEF.md` §5's "What it shows" column becomes neutral: it names the kind of world each brief is, never its gaps.
- C0 lists every phrase it changed.
- C1 adds a test: the sandbox's onboarding files contain none of the three briefs' graded gap phrases, read from
  each brief's "Expected outcome" note.

### 3.9 What stays unchanged

ON-1/2/3 rounds, their scoring and their ledger; the Claude command and allowlist; the ceilings; CI never runs an
agent. Two changes reach ON-x rounds too, and are stated here rather than hidden (R-b1):
- the process-group kill (§3.4, B-6) applies to every round, because killing only the direct child was a defect for
  ON-x as well;
- the guard is unchanged for ON-x rounds; its refusal of `mineworld server` applies to brief rounds only (B-10).

The auth check, `--milestone`, `rounds.log` and the caps apply to brief rounds only.

---

## 4. Commit plan

Each commit tracks implementation, deterministic validation and LLM review separately. Each ticked box points to its
evidence in §9 (implementation session of 2026-11-29).

### C0 — PROTOCOL amendments

**Scope:** `tools/onboarding/PROTOCOL.md`:

- §1: intervention, brief round;
- §2: `onboarding/` in the sandbox for brief rounds;
- §3: the brief preamble; Codex placeholder (verify);
- §4: BR-1/2/3;
- §5: A-checks and verdict words;
- §6: gaps from `brief.md`; diff confinement;
- §10: BR ledger.

Also `README.md` usage, and the bounded ON-a docs fixes:
- `ONBOARDING.md` §5 names `work/worlds/<id>-look` as the world-local pack's place (F1);
- `ONBOARDING.md` §6 gets new gap examples, and C0 audits `BRIEF.md` for other answer leaks (F3, §3.8).

- [x] Implementation. → §9.1.
- [x] Validation: `check_doc_headings.py`. → §9.1.
- [x] Review: no ceiling relaxed; ON-1/2/3 text untouched except cross-references. → §9.1.

### C1 — Brief rounds in `run.py` and `assemble.py`

**Scope:**
- `--brief`, note stripping;
- `preamble-brief.txt`;
- sandbox `onboarding/`;
- `worlds_in` both layouts, exactly one world;
- diff confinement in `audit.py`;
- gaps from `brief.md`;
- `summary.json` schema 2 skeleton (`times`, `interventions: null`);
- **the spending safeguards of §3.7 for the Claude runner (R-b1):**
  - the auth-mode check and its attestation fallback (`--auth-confirmed`, B-9);
  - `--milestone` (required for `--brief`), the append-only `rounds.log` written at round start, and the cap refusal
    (B-3);
  - rate-limit detection, recorded `INCONCLUSIVE` with no retry;
  - the process-group kill at `WALL_SECONDS` (B-6);
  - the guard's refusal of `mineworld server` in brief rounds (B-10).

  The Codex halves (its auth status, its rate-limit event, its process tree) are C3's.

Tests: a fake-agent fixture `tests/fixtures/br1/` (a tiny world plus `brief.md`).

- [x] Implementation. → §9.2.
- [x] Validation (pytest, fake agent): (→ §9.2)
  - the note is stripped and the prompt holds no "Expected outcome";
  - the sandbox has the two onboarding files and no `briefs/`;
  - a missing heading is refused;
  - two worlds fail A1;
  - confinement in both directions (B-7): writes to `work/worlds/<id>-look`, `work/saves`, `work/entities` and
    `work/STATUS` are **not** void; a write into `guide/` **is** void; a stray file elsewhere under `work/` is
    void or flagged as Q-OB-13 rules;
  - a gap without a class is flagged;
  - safeguards (R-b1), each with the fake agent:
    - a fourth round for one CLI in one milestone is refused;
    - a round with a different `--model` in the same milestone still counts: the cap is not reset;
    - a round with no recognised auth status and no `--auth-confirmed` is refused; the attestation path (status
      output recorded, `--auth-confirmed` given) is accepted and recorded;
    - a fake agent that spawns a long-lived child is killed with its child at the wall limit (the child's pid is
      gone afterwards);
    - `mineworld server` through the guard is refused (exit 126) in a brief round and allowed in an ON-x round;
    - a fake rate-limit result event is recorded `INCONCLUSIVE`, and the agent is started exactly once.
- [x] Review: ON-1/2/3 paths unchanged (existing tests green); no safeguard can be bypassed by an argument other → §9.2.
      than the recorded `--rerun-of`/`--fix` and `--auth-confirmed`.

### C2 — Post-round checks

**Scope:**
- `tools/onboarding/checks.py`: A1–A7, A9;
- `seat.py`, the generic MCP seat. **Boundary proposed in Q-OB-10, pending the operator:** the seat drives the
  public `mineworld-agent mcp` through the official MCP Python client. `tools/onboarding` becomes a uv workspace
  member whose one dependency is the `mcp` client already locked for `clients/agent`. It is recorded as a DEP note.
  It does not import `clients/agent/tests/` helpers (test-private, another module). **Pending Q-OB-10.** If it is
  approved, C2 also changes the root `pyproject.toml` (workspace members), `uv.lock`, `scripts/ci_layer.py`'s
  comment at :326-329 ("not a workspace member") and PROTOCOL §9 (B-6);
- `rubrics/BR-{1,2,3}.toml`;
- `score.py` ranges and named seats.

The far-field rule is `NOT YET DRAWN` plus the refusal.

- [x] Implementation; **verify** `inspect` output for R3 and the 3D join probe. → §9.3; A5c recorded NOT RUN by the stop rule.
- [x] Validation (`real_binary`). **CI (F7):** `ci.yml`'s `python (<os>, python)` jobs run `ci_layer.py`'s → §9.3; local PASS, remote CI pending.
      `python` layer. That layer builds the binary and runs `pytest tools/onboarding` without deselecting
      `real_binary`, on Linux, macOS and Windows. It is a test layer, so under ARC-154 it runs on milestone/full runs,
      not on every PR. `python-smoke` deselects `real_binary`. A5a also needs `mineworld-agent` and the `mcp` client
      in that job (C2 adds them). Local and remote results are recorded separately:
  - on the `br1` fixture: A2, A3 with R3 PASS; A5a ≥ 1 accepted; A6 same positions and replay/inspect exit 0;
  - A5b/A5c `NOT YET DRAWN` with `FAR_FIELD_…` (Godot via `with-slot.sh`, `real_godot` marker, not in CI's
    default);
  - negative: a world with a never-entered place fails R3 naming it;
  - a rubric miss fails naming the brief line.
- [x] Review: no check starts a model; every server is loopback, on a scratch save, stopped in `finally`. → §9.3.

### C3 — Codex runner

**Scope:** `run.py` `codex-allowlist`; `escape_test.py --agent-command`; PROTOCOL §3 filled from the verified flags.

- [x] Implementation: only after `codex exec --help` (operator's installed version) and the docs are recorded in the → §9.4: recorded stop.
      ledger; otherwise stop and report (§3.4).
- N/A Validation: the command builder's tests (flags present, no bypass, env allowlist); the guard half of the escape → §9.4: no Codex command exists to test; the refusal is tested.
      test in CI; the CLI half is operator-run in ON-g. Codex safeguards (R-b1) with the fake agent: the auth check
      or its attestation, the cap counted with Claude's log per CLI, the Codex rate-limit event → `INCONCLUSIVE`, and
      the process-tree kill.
- [x] Review: equal strictness item by item against §3.2's Claude list. → §9.4 and PROTOCOL.md §3.5's table.

### C4 — Interventions and the ledger

**Scope:** `record.py`; `run.py ledger`; `.structured-coding/plans/onboarding/rounds.md` (header plus the fake-agent
dry-run row marked DRY).

- [x] Implementation. → §9.5.
- [x] Validation: (→ §9.5)
  - `ledger` refuses `interventions: null`;
  - a non-zero count without notes is refused;
  - the row's SHA matches the files.
- [x] Review: the row has every A-column; nothing defaults to PASS. → §9.5.

### C5 — Dry run end to end (no model)

- [x] `run.py --brief BR-1 --agent-command fake --budget 0.01` on a clean checkout produces a complete evidence folder
      and ledger row; recorded here. Real rounds are ON-g. → §9.6.

---

## 5. Acceptance

- **AC-ONb-1** A fake-agent BR-1 round produces `summary.json` schema 2 with A1–A9 verdicts, and a ledger row, on
  macOS and Linux (and Windows for everything but the bash 2D launcher).
- **AC-ONb-2** Each new check bites: a planted defect per check (never-entered place, no accepted action, moved person
  after restart, replay mismatch, unclassified gap, two worlds, a write outside the world) turns it red.
- **AC-ONb-3** No ceiling changed; CI runs no agent; ON-1/2/3 results unchanged on their fixtures.
- **AC-ONb-4** 2D/3D on a world without a far field is `NOT YET DRAWN` with the refusal line, never PASS (INV-ON-6).
- **AC-ONb-5** Codex: either an allowlist with the escape test's guard half green, or a recorded stop with the
  missing flags.
- **AC-ONb-6** The spending safeguards hold in code, each shown by its fake-agent test (C1, C3): a fourth round per
  CLI per milestone is refused and a model change does not reset the count; a round without a recognised
  subscription status or `--auth-confirmed` is refused; the wall limit kills the agent's whole process tree; `server`
  is refused in brief rounds; a rate-limit hit is `INCONCLUSIVE` with no retry.

## 6. Test ownership

```text
UNIT/INTEGRATION (pytest, real binary, fake agent; CI python layer): prompt assembly, sandbox, audit rules, each
  A-check on fixtures, ledger rendering, intervention recording.
GODOT (local, with-slot): A5b/A5c refusal path; the drive once ON-c1 lands.
GATE (real agent, ON-g only, operator-attended): the brief rounds themselves.
STATIC: ruff, pyright strict (tools/onboarding is in PYTHON_TOOLS).
```

## 7. Execution contract (proposed; confirmed at freeze)

```text
PROJECT / PR:              onboarding ON-b — brief rounds in the harness
PRIMARY DESIGN DOC:        .structured-coding/plans/onboarding/pr-01b-brief-harness.md
RELATED / BINDING DOCS:    step-01-brief-to-playable-world.md; tools/onboarding/PROTOCOL.md; docs/onboarding/*;
                           pr-01c-setting-far-fields.md (#586)
IMPLEMENTATION BASE:       origin/main at dispatch
APPROVED SCOPE:            C0–C5 of this design, as frozen
FROZEN INVARIANTS:         <proposed: QS25-3 ceilings; no model in CI; no credential read; INV-ON-1…6; ON-1/2/3
                           unchanged>
AUTONOMOUS VALIDATION BUDGET: <proposed: fake-agent rounds only; zero real agent rounds (ON-g); local Godot through
                           with-slot.sh>
ENDPOINT AUTHORITY:        commit, push, PR, CI repair: proposed autonomous (source: the operator's freeze, to be
                           quoted) · real agent rounds: none in ON-b · merge: operator only
```

## 8. Freeze questions (with recommendations; all pending operator)

**Ruled 2026-11-29 (operator, primary session):** every question below is answered as recommended.

| # | Question | Recommendation |
| --- | --- | --- |
| Q-OB-1 | **Pending operator.** Scored agent sees `ONBOARDING.md` + `BRIEF.md` + the stripped brief, not `briefs/`? | **Yes** (step §5). 建议：只给这三样，不给其他 brief 的说明。 |
| Q-OB-2 | **Pending operator.** Checks run after the agent exits, by the harness, on a copy, model-free (not by the agent)? | **Yes.** Evidence never comes from the agent's claims (A4). 建议：由 harness 事后检查。 |
| Q-OB-3 | **Pending operator.** Until ON-c1 lands, 2D/3D are `NOT YET DRAWN` with the refusal, and BR-1/BR-2 cannot pass A5b — the step's gate then waits for ON-c? | **Yes.** No shortcut (INV-ON-6). 建议：是，等 ON-c。 |
| Q-OB-4 | **Pending operator.** Interventions entered by the operator after each round (`record.py`), ledger refuses a row without them? | **Yes.** 建议：是，每轮后由操作员录入。 |
| Q-OB-5 | **Pending operator.** Evidence outside Git (`_evidence/onboarding/`), ledger in `.structured-coding/plans/onboarding/rounds.md` with SHA-256? | **Yes**: transcripts may hold personal paths. 建议：证据放仓库外，台账在仓库内。 |
| Q-OB-6 | **Pending operator.** Codex: build `codex-allowlist` only from verified flags; stop and report if it cannot match Claude's strictness? | **Yes.** 建议：先核实 `codex exec --help`，做不到同等严格就停下汇报。 |
| Q-OB-8 | **Pending operator.** The vendor-terms confirmation (step §8.1) is a precondition for ON-g, not ON-b (ON-b runs no real agent)? | **Yes.** 建议：ON-b 不跑真 agent；条款确认放在 ON-g 前。 |
| Q-OB-9 | **Pending operator.** Implementer. | **Opus** for C1–C3; Haiku may take C4 under review. 建议：C1–C3 用 Opus。 |
| Q-OB-10 | **Pending operator.** May the onboarding harness become a Python workspace member that uses the already-locked `mcp` client to play through the public `mineworld-agent mcp`, instead of borrowing `clients/agent`'s private test helpers? | Reviewer: **yes** (`mcp>=2.2,<2.3` is already locked for `clients/agent`; C2 then changes `pyproject.toml`, `uv.lock`, `ci_layer.py` and PROTOCOL §9). |
| Q-OB-11 | **Pending operator.** Should the post-round checks get their own 2-hour limit per round, separate from the agent's 1 hour, with BR-2's 365-day run counted as a failure if it does not finish in time? | Reviewer: **yes, after a measured run.** C2 times a 365-day run on a world of BR-2's size and reports if it takes more than half the ceiling. |
| Q-OB-12 | **Pending operator.** Which model should each agent CLI be scored with, and are the CLI version and model frozen for a whole milestone? | Reviewer: Claude Code with an explicit Opus-class `--model`, and Codex's default model, both recorded exactly (the resolved model id from the transcript's init event) and frozen per milestone. A model change does not reset the round cap. |
| Q-OB-13 | **Pending operator.** May a scored agent write only its world folder, its `<id>-look` folder, `work/entities`, `work/saves` and `work/STATUS`, and should any other file void the round or only be flagged? | Reviewer: **that set; void for any write outside `work/` or to a protected path, flag (not void) a stray file inside `work/`.** |
| Q-OB-14 | **Pending operator.** To stop the onboarding docs giving away the graded answers, should their gap examples be rewritten (driving, hotel booking, and `BRIEF.md`'s examples table), rather than only noting that BR-3 then measures doc-following? | Reviewer: **rewrite** (§3.8). |
| Q-OB-15 | **Pending operator.** Before every real agent round, must the harness check — and you confirm — that the CLI is on your subscription login, and refuse a fourth round per CLI per milestone? | Reviewer: **yes, enforced in code**, with the start-of-round log (B-3) and the attestation fallback (B-9). |
| Q-OB-16 | **Pending operator.** Should A7, "time to first playable world", stop at the first action the world accepts from the scripted MCP player (measurable today), rather than at the first 2D walk (blocked until ON-c1)? | Reviewer: **yes; agent time plus A5a's own time**, not the 14-day run before it. |
| Q-OB-17 | **Pending operator.** Are real agent rounds run only on macOS (and Linux if you have a login there), with Windows reported as not run? | Reviewer: **yes** (PROTOCOL: the Windows operator path is untested). |

## 9. Evidence ledger

### 9.0 Execution state (implementation session, 2026-11-29)

```text
PROJECT / PR:          onboarding ON-b — brief rounds in the harness
IMPLEMENTATION BRANCH: onboarding/on-b-brief-harness (worktree /Users/yuema137/mineworld-worktrees/impl-on-b)
IMPLEMENTATION BASE:   origin/main @ bb662ef7 (design frozen in #591, ac57ffe3)
ENDPOINT AUTHORITY:    implementation, local validation, semantic commits, branch push, PR open/update, CI repair:
                       authorized (coordinator dispatch 2026-11-29, under the operator's freeze of 2026-11-29);
                       real agent rounds: none (ON-g; dispatch: "Do NOT start a real agent round");
                       spending: none (dispatch: "Spend nothing"); merge: operator only.
VALIDATION BUDGET:     scripted/recorded rounds only; heavy jobs through cast-slots/with-slot.sh.
PARALLEL LANE:         ON-c1 (impl-on-c1) also edits docs/onboarding/ONBOARDING.md §5 (its C4). ON-b changes one
                       line there (the `worlds/<id>-look` place); ON-c1's C4 rewrites the paragraph and keeps it.
```

**Deviation D-b1 (branch name).** The design names `docs/pr-design-on-b-brief-harness`, the design PR's branch. That
branch is merged (#591) and still checked out by the design worktree `design-on-b`, so it cannot be reused without
taking another session's tree (CLAUDE.md §3.1). Implementation runs on `onboarding/on-b-brief-harness`. Impact: none
on scope.

### 9.1 C0 — PROTOCOL amendments

- Implementation: `tools/onboarding/PROTOCOL.md` §1 (brief round, ON round, manual intervention, milestone), §2 rule 5
  (`onboarding/`, no `briefs/`), §3.1 (the brief preamble), §3.3 item 4 (guard refuses `server` in brief rounds, via
  the `bin/brief-round` marker), §3.5 (Codex: the verified flags and the recorded stop — the C3 verification was done
  before C0 was committed, so its result is written here once), §4.2 (BR-1/2/3), §5.1 brief rubric fields, §5.2
  (A1–A9, integrity rules, verdict words, check ceiling), §6 (gaps from `brief.md`, diff confinement), §8.1 (process
  tree kill), §8.4 (brief round command, auth check, caps, rate limit, platforms, outputs), §9, §10.2 (brief ledger,
  `record.py`, `run.py ledger`). `README.md` usage.
- Bounded ON-a docs fixes (F1, F3/§3.8, Q-OB-14), every phrase changed:
  - `ONBOARDING.md` §5: "a **world-local Presentation Pack** beside the world" now names `worlds/<id>-look`,
    `worlds/<id>-look/3D` and `worlds/<id>-look/2D` (one line; ON-c1 C4 rewrites the paragraph).
  - `ONBOARDING.md` §6: "driving a car on a road; booking a hotel room" → "a hot-air balloon flight; a game of
    tennis"; "a 40-minute walk, not a drive" → "a picnic on the hill, not a balloon flight". (The design suggested a
    cable car; not used, because a cable car is a vehicle and hints at BR-3's graded vehicle gap.)
  - `BRIEF.md` §5: column "What it shows" → "What kind of world"; the three cells "a world built almost entirely from
    bundled packs", "scale: building a declared slice, and saying what the full city needs", "a required capability
    that does not exist yet (driving), reported as a gap, never faked" → "a holiday resort on the coast, with staff and
    guests", "a large, crowded city", "a hilltop village whose families live spread out along a valley".
  - Audit of the rest of `BRIEF.md` and `ONBOARDING.md` for answer leaks: none of booking, check-in, swimming, subway,
    bus, driving, headlights remains (`grep -i`). §4's caps and "declared slice" are general instructions, not one
    brief's answer, and stay.

- [x] Implementation.
- [x] Validation: `python3 scripts/check_doc_headings.py` → "257 numbered sections across 356 documents, none
      duplicated", exit 0 (PASS).
- [x] Review (self, diff read in full): no ceiling relaxed (§8.1 unchanged except the added tree kill); the ON-1/2/3
      table, rubrics and §5.1 checks unchanged; §3.1's "the same for every round" narrowed to "every ON round" because
      brief rounds have their own preamble.

### 9.2 C1 — brief rounds in `run.py`, `assemble.py`, `guard.py`, `audit.py`

**Commit shape (D-b2).** C1–C4's code is one semantic commit. `run.py`'s brief path wires the safeguards (C1), the
post-round checks (C2), the Codex refusal (C3) and the recorded summary and report (C4); splitting it by file would
leave heads that do not import. The workspace-member change (Q-OB-10) is its own commit before it, the ledger and
dry-run row one after it.

- Implementation:
  - `brief_round.py` (new): `BRIEFS`, `brief_text` (strips at `## Expected outcome on this build`, refuses a brief
    without it), the round log (`Round`, `logged`, `check_caps`, `append`, `ROUND_LOG`), the login check (`classify`,
    `check_auth`, `Auth`), `rate_limited`.
  - `instructions/preamble-brief.txt` (new).
  - `assemble.py`: `assemble(..., onboarding=True)` copies `ONBOARDING.md` and `BRIEF.md` into `onboarding/` and
    writes the guard's marker `bin/brief-round`.
  - `guard.py`: `server_refusal` (exit 126 for `mineworld server` when the marker exists).
  - `audit.py`: `find_worlds` (both layouts), `sections`, `missing_sections`, `brief_gaps`, `manifest`,
    `allowed_write`, `explained_paths`, `confinement`; `audit(..., brief=True)` reads gaps from `brief.md`
    (classified ones into the new `Audit.gaps`, unclassified ones as stuck `unclassified-gap`).
  - `run.py`: `--brief` (mutually exclusive with `--instructions`), `--milestone`, `--auth-confirmed`, `--rerun-of`,
    `--fix`, `--no-clients`; `run_brief_round`; `start_agent` + `kill_tree` (process-group kill at `WALL_SECONDS`, for
    ON rounds too); `resolved_model`; `check_environment`; `commit`; summary schema 2.
  - `fake_agent.py`: a brief round copies `tests/fixtures/br1/baia-serena` (new fixture, with `brief.md`) to
    `work/worlds/`, emitting a `Write` event per file.
- External facts verified (implementation rules §2), each from the installed tool, read-only:
  - Claude Code 2.1.332: `claude auth status --json` prints `loggedIn`, `authMethod` (`claude.ai` for a
    subscription login), `apiProvider`, `subscriptionType`, and the account's e-mail and organization, which the
    summary never keeps. The stream-json schema in the installed bundle defines `rate_limit_event` with
    `rate_limit_info.status ∈ {allowed, allowed_warning, rejected}` and the `result` field `api_error_status`.
- Deviations:
  - **D-b6 (Windows tree kill).** The design names a job object; the code uses `taskkill /T /F` (standard tool, no
    ctypes surface). A job object would also catch orphans whose parent already exited; Windows real rounds are not
    run (Q-OB-17), so the gap is recorded rather than built. The kill test is POSIX-only.
  - **D-b7 (round log place).** `~/mineworld-worktrees/_evidence/onboarding/rounds.log`, a fixed path, not derived
    from `--out`, so choosing another evidence folder cannot reset the count.
  - The cap's order: the total cap (3 first rounds per CLI per milestone) is checked before the one-run-per-brief
    rule, so a fourth round is refused as such (found by the test; with three briefs the per-brief rule alone would
    always have fired first).
- [x] Implementation.
- [x] Validation (local, macOS, `MINEWORLD_BIN` = this worktree's `target/debug/mineworld` built at `bb662ef7`):
  `tests/test_brief_rounds.py` 23 passed: note stripped for BR-1/2/3 and the prompt holds no "Expected outcome";
  sandbox has the two onboarding files, the marker and no `briefs/`; missing heading refused; graded gap phrases
  (read from each note) absent from both onboarding files; confinement both ways (allowed set and saves not void;
  `guide/` write and a deleted `bin/mineworld` void; a stray `work/notes.txt` stuck not void; an unwritten
  `people/ghost.yaml` `unexplained-write`); unclassified gap flagged; fourth round refused; model change does not
  reset; rerun rules; auth refused without `--auth-confirmed` and for API-key/Console status, attestation accepted and
  recorded; wall-limit kill takes the child (pid gone); `server` refused in a brief round only; rate limit →
  `INCONCLUSIVE`, agent started once; `codex-allowlist` refused. Two worlds failing A1 is in `test_checks.py`.
- [x] Review (self): ON rounds unchanged except the tree kill (stated in §3.9): `tests/test_assemble_and_run.py`,
  `test_audit.py`, `test_score.py` all green in the full `pytest tools/onboarding` run. No safeguard is bypassed by an
  argument other than `--rerun-of`/`--fix` and `--auth-confirmed`: the log path is fixed, the stand-in is the only
  literal command, and the status check runs under the agent's environment.

### 9.3 C2 — post-round checks

- Implementation: `checks.py` (new; A1–A7, A9 and `run_checks`), `hosted.py` (new; `Context`, `Server`,
  `free_seat`, `play_seat`, the save readers `facts_of`, `entity_of`, `fact_count`, `resumed_elsewhere`,
  `compare_positions`), `seat.py` (new; the generic MCP seat), `rubrics/BR-{1,2,3}.toml` (new), `score.py`
  (`Binary.env`, `cites`, `stride`, people ranges, `[seats] lm`, `[market] days`). Q-OB-10 approved: no import of
  `clients/agent/tests/`.
- **Verify items, with their results:**
  - R3: `inspect` lists only the newest facts and `biography` only biographical ones; the design's fallback, the
    `perceived` export, is used: its readable form prints `place=KEY` per fact (PROTOCOL.md §5.2.1). Not a
    harness-private read of save internals.
  - A6 positions: no CLI prints positions at a revision directly; they are derived from public output (`perceived`
    readable + `--json` joined by fact id, `biography`'s `(entity N)`, `inspect`'s `facts N`), so the stop rule does
    not fire.
  - **3D join probe: none.** `mineworld-slice` joins a hosted world only interactively (`--server … --world-key`);
    its headless modes (`--observe`, `--drive`, `--station-walk`) self-host worlds under the checkout. By the C2 stop
    rule no probe is added: A5c is `NOT RUN` with that reason (D-b8).
- Deviations and discoveries:
  - **D-b3 (seat with nothing offered).** The first dry run's A5a failed: the seat stood alone in the lobby, so no
    offer was listed. The seat now walks to the first exit's place when nothing is offered; `walk_to` is an act the
    world accepts or refuses like any other. A world where the seat can do nothing still fails (tested).
  - **D-b11 (A6 rule).** A dry run's A6 failed for a person mid-walk through a passage at the stop: the save records
    `arrived` (new place) before `person-entered-place` (from the old place). The rule now accepts only that pattern
    as an explained move; a walk started elsewhere still fails (tested on synthetic facts).
  - **D-b5 (stride).** `mineworld run --headless` refuses a world with 30 or more seats at the default stride
    (ARC-341: "pass --stride with a larger divisor of the pace"). A brief world may have 40 people (BRIEF.md §4), so
    `score.stride` adds the smallest divisor of 900 above the seat count; worlds under 30 seats (every ON world) run
    exactly as before.
  - **D-b4 (rubric fields).** Beyond the design's two fields: `[market] days` (BR-1's Saturday party, BR-3's Saturday
    market), `[headless] days` (BR-2's 365), `[gaps] required` (BR-3's driving), and a `cites` string per section,
    because a TOML comment cannot be printed in a miss's evidence.
  - **D-b9 (claimed but present).** Not automated: it needs judgement linking a gap's words to a rubric item. It is
    the last item of `report.md`'s reviewer checklist, answered by `record.py --reviewer-gaps`.
  - **D-b13 (model-free proof).** The design's test with an `lm` world and a server log was not built; the test
    plants `OPENAI_API_KEY`, `ANTHROPIC_API_KEY` and `MINEWORLD_ADMIN_TOKEN` and shows none is in the checks'
    environment, the server runs `--town` rule controllers, and the played seat is never an `lm` one.
  - **D-b14 (size).** `checks.py` reached 749 lines and was split: verdicts in `checks.py` (≈430), processes and save
    reading in `hosted.py` (≈370). `a3` was split into `r3`, `long_run` and `a3`; `run_checks` into `a5`, `skip`,
    `timed`.
- [x] Implementation.
- [x] Validation (local, macOS, real binary, real server, real adapter): `tests/test_checks.py` 11 passed, 1
  deselected (`real_godot`): the BR-1 fixture passes A1, A2, A3 (R3: 3 places), A5a (`walk_to: accepted`), A6 (both
  variants resumed, two replays exit 0), A7, A9, and A4 fails naming the brief's lines; a never-entered `pier` fails R3
  by name; a seat with nothing to do fails A5a; a save with its last fact deleted fails `replays`; a person moved by
  the restart is caught and a walk through a door is not; two worlds and a missing `brief.md` section fail A1; an
  unclassified gap and BR-3 without driving fail A9; the B-4 pack rule; the scrubbed environment; the stride.
  Godot (`real_godot`, through `with-slot.sh`): see §9.6. **Remote CI:** pending on the PR's exact head (the
  `python (<os>, python)` layer runs the `real_binary` tests on milestone runs only, ARC-154).
- [x] Review (self): no check starts a model (`--town` rule controllers; no `lm` seat played; no provider in the
  environment); every server listens on `127.0.0.1:0`, on a save under the evidence folder's `checked/saves/`, in its
  own process group, and is stopped in `finally` (graceful EOF, or SIGKILL to the group for the kill variant).

### 9.4 C3 — Codex runner: recorded stop

- `codex exec --help`, `codex login --help` and `codex sandbox --help` of the operator's installed `codex-cli 0.171.0`
  were read on 2026-11-29; `codex login status` prints `Logged in using ChatGPT`. The item-by-item comparison is
  PROTOCOL.md §3.5's table: no read confinement, no shell allowlist (execpolicy rules default to running unmatched
  commands in the sandbox, and `--ignore-rules` drops them), no turn bound, no cost bound. So C3 **stops**, as §3.4
  prescribes (AC-ONb-5, "a recorded stop with the missing flags"). `run.py` refuses `codex-allowlist` with a pointer
  to §3.5; a Codex round in ON-g uses the operator-typed fallback and is reported, never gating.
- Not done, because there is no Codex command to test (D-b12): `escape_test.py --agent-command`, and the Codex
  halves of the safeguards. The round log already counts per CLI, so a future runner inherits the caps.
- [x] Implementation (the refusal and the record). N/A the command builder's tests. [x] Review: the comparison table.

### 9.5 C4 — interventions and the ledger

- Implementation: `record.py` (new): `record` (writes `interventions.json`; fills `interventions`,
  `reviewer_gaps`, A8; refuses a count without one note each, a malformed verdict, and evidence that no longer hashes
  to the round's), `ledger_row` (refuses `null` interventions or reviewer verdict, and a transcript or evidence
  mismatch; 29 columns; a stand-in row's round cell carries `(DRY: scripted stand-in)`), `evidence_sha256`,
  `a_columns`, `report_md` (moved out of `run.py` to keep it under 600 lines). `run.py ledger EVIDENCE`.
  `.structured-coding/plans/onboarding/rounds.md` (new): header; the DRY row is C5's.
- [x] Implementation.
- [x] Validation: `tests/test_record.py` 2 passed: a stand-in BR-1 round gives schema 2 with A1–A9 (A8 `null`), no
  void or stuck item, the resolved model and the times; `ledger` refuses before `record.py`; 2 interventions with 1
  note refused; `disagree:` without a reason refused; a missing reviewer verdict refused; the row has 29 cells, its
  transcript SHA-256 is the file's, A5b/A5c show `NOT RUN`; an edited `report.md` and an edited transcript are refused.
- [x] Review (self): every A-column is in the row; a check that did not run shows `NOT RUN`, never PASS; A8 shows the
  operator's count only.

**Mutation checks (local):** seven mutations, each killed by its test: the guard's server refusal removed; the cap
raised to 4; `killpg` removed; outside-write demoted to stuck; `resumed_elsewhere` always accepting; the note no
longer stripped (three tests); R3 ignoring never-entered places.

**Whole folder (local):** `uv run --locked ruff check`, `ruff format --check`, `pyright` (strict) on
`tools/onboarding`: clean. `pytest tools/onboarding`: 71 passed, 1 deselected (`real_godot`), 119 s; the smoke
selection `-m "not real_binary"`: 48 passed, 24 deselected. Largest files: `run.py` 613, `checks.py` 452, `score.py`
452, `audit.py` 448 lines.

### 9.6 C5 — dry run end to end (no model), and what remains open

```text
Validation:
  command:   run.main(--brief BR-1 --agent-command "{python} tools/onboarding/fake_agent.py {sandbox}" --budget 0.01
             --milestone dry-on-b --auth-confirmed --no-clients --binary target/debug/mineworld
             --out mineworld-worktrees/_evidence/onboarding/on-b-dry/br1-dry-20261129), through a scratch driver
             that only points ROUND_LOG at on-b-dry/dry-rounds.log, so a DRY round never enters the operator's log
  head:      fa163cdc, clean tree (the row's commit cell has no +dirty)
  then:      record.py … --interventions 0 --reviewer-gaps agree; run.py ledger …
  result:    verdict COMPLETE; A1 A2 A3 PASS, A4 FAIL (the fixture is a 3-person slice, not the resort), A5a PASS
             (walk_to accepted), A5b NOT RUN (--no-clients), A5c NOT RUN (stop rule), A6 PASS, A7 2.7 s, A8 0, A9
             PASS; no void, no stuck item
  evidence:  prompt.txt, transcript.jsonl, agent.stderr.txt, work/, checked/ (world copy, saves, seat log),
             summary.json (schema 2), report.md, interventions.json
  ledger:    the DRY row in rounds.md
  verdict:   PASS (the pipeline produced a complete evidence folder and a checkable row with no model)
```

- [x] C5 dry run.

**Measured after the PR opened** (both through `with-slot.sh`, binary of `bb662ef7`, debug build):

- **Q-OB-11:** a 365-day `run --headless --seed 1 --stride 45` of a generated BR-2-sized world (40 people, 10 places
  in a street, presence/movement/conversation) exited 0 with 365 day lines and `faults 0`, 3 713 989 facts, in
  **233 s wall** (138 s user). That is 3 % of the 7 200 s check ceiling, well under half, so the ceiling stands as
  ruled. A world with more packs will be slower; ON-g's first BR-2 round records its own figure in A3's evidence.
- **A5b (`real_godot`):** `pytest tools/onboarding/tests/test_checks.py -m real_godot` → 1 passed (6.96 s): the 2D
  drive joined the A5a-style server and the client refused the fixture world for its missing far field, so A5b is
  `NOT YET DRAWN` with the refusal line, never PASS (INV-ON-6, AC-ONb-4).
### 9.7 Red-team review of #624 at `ce836176` (PASS-WITH-NITS, `_reviews/624-20261129.md`) and its fixes

1. **M-1, operator gate.** `--auth-confirmed` is a flag any shell can pass. Added `brief_round.operator_gate`, called
   for `claude-allowlist` before anything is made: it refuses when an agent-session marker is set (`CLAUDECODE`,
   `CLAUDE_CODE_ENTRYPOINT`, `CLAUDE_CODE_SESSION_ID`, `CODEX_SANDBOX`, `CODEX_SANDBOX_NETWORK_DISABLED`,
   `CODEX_THREAD_ID`, `AI_AGENT`), when standard input is not a terminal, and unless `I attend <brief> for
   <milestone>` is typed back. The stand-in is exempt. The remaining limits are stated in PROTOCOL.md §8.4 item 2a:
   a pseudo-terminal plus cleared variables defeats it, and the markers may change with a CLI release; the binding
   rule stays ON-g's attended operation. Tests: `test_a_real_round_needs_the_operator_typing_at_a_terminal_…`
   (every marker, no TTY, three wrong phrases, the right one) and `test_a_real_round_from_inside_an_agent_session_…`
   (refused before the evidence folder or the round log exists). Mutations: dropping the marker check, and dropping
   the TTY check, each killed. Local: `pytest tools/onboarding -m "not real_binary"` 50 passed; ruff, pyright clean.
   The change sits before assembly, so the `real_binary` results of §9.2–9.6 are unaffected (not re-run: this
   worktree's build cache was deleted per the lane brief).
2. **`seat.py` needs `uv run`.** Stated in `run.py`'s docstring and `README.md`; `seat.py`'s docstring already said it.
3. **ONBOARDING.md §5 and ON-c1.** The `worlds/<id>-look` line is a contract statement owned by ON-c1's design (far
   fields and setting packs). **Whichever of ON-b and ON-c1 merges second adopts ON-c1's wording** for that line
   (ON-c1 C4: `mineworld far-field <id> --setting <s> --into worlds/<id>-look`, clients opened with
   `--far-field=worlds/<id>-look/2D` or `/3D`). The path itself is the same in both, so `checks.pack_flag` needs no
   change either way.
4. **Does CI run the `real_binary` onboarding tests on this PR? No.** The `python (<os>, python)` job, which runs
   `pytest tools/onboarding` unfiltered, is full-mode only (ARC-154); on a component PR only `fast` runs. The
   impact-selected per-PR mode is the CI economy lane's: open PR #540 (`ci-econ-impact-select`) already lists
   `tools/onboarding` among `ci_layer.PYTHON_AREA_COMMANDS` and among the binary-driving areas, so after #540 merges,
   a change under `tools/onboarding/` runs this layer per PR. ON-b does not duplicate that mode in a second place
   (it would conflict with #540's `ci_changes.py`/`ci_layer.py`). Until then the `real_binary` evidence is the local
   run of §9.5 (71 passed) and the milestone run. Note for #540: ON-b edits `ci_layer.py`'s comment above
   `PYTHON_TOOLS` (lines 326–329); a textual conflict there is a comment-only merge.

- **Remote CI on `3bd0fc26`** (PR #624): `changes`, `fast` (ruff, ruff format, pyright, doc checks), `removability`,
  `test`, `test-macos`, `test-windows`: pass; the `python (<os>, python)` test layer is skipped on component PRs
  (ARC-154) and runs at the milestone.

### 9.8 Post-merge defect: `mcp` outside `clients/agent` (INV-S27-9, ARC-96)

**Finding.** #624 merged with `tools/onboarding/pyproject.toml` declaring `mcp` and `seat.py` importing it. The
frozen invariant INV-S27-9 (`ARC-96`) keeps `mcp` a dependency of `clients/agent` alone, imported by its one adapter
module. The full Python layer (run 46375455347) failed `clients/agent/tests/test_mcp_confined.py`'s
`test_mcp_is_a_dependency_of_the_member_alone` and `test_no_file_outside_the_member_imports_mcp`. ON-b's design
(Q-OB-10) had proposed the `mcp` client without checking that invariant; the review and the per-PR `fast` layer did
not run the confinement test.

**Fix (complies with the invariant; it is not amended).** `seat.py` now plays through `mineworld_agent`'s public
`Player` (its package API, `from mineworld_agent import Player, PlayerConfig, JoinArgs, ObserveArgs, AttemptArgs,
WalkToArgs, LeaveArgs, View`), the library `mineworld-agent mcp` serves for every tool, with the SDK's `Invite` as
credential. The join, view, offer and act path is the adapter's own; only the MCP framing is not exercised, and that
is `clients/agent`'s tests' to own. `tools/onboarding/pyproject.toml` now declares `mineworld-agent` and
`mineworld-sdk` (both workspace), never `mcp`; `uv.lock` updated; PROTOCOL.md §5.2 (A5a) and §9, README, comments
reworded. Branch `fix/onboarding-mcp-confined`, worktree `fix-onb-mcp`.

**Validation (local, macOS, binary built at `6680dee5` + this fix):** `clients/agent/tests/test_mcp_confined.py` 4
passed; `pytest tools/onboarding` (real_binary included, through `with-slot.sh`) 73 passed, 1 deselected (`real_godot`),
A5a still accepting an act through `Player`; `ruff check`, `ruff format --check`, `pyright` clean. Mutations: a direct
`import mcp` re-added to `seat.py` fails `test_no_file_outside_the_member_imports_mcp`; `mcp` re-added to the
member's `pyproject.toml` fails `test_mcp_is_a_dependency_of_the_member_alone`. Both killed.

**Follow-up (red-team review of #631, `_reviews/631-20261130.md`).** Item 1 (MEDIUM): with the MCP framing gone,
A5a no longer checked the adapter's per-world result step, `mcp_server._answer`, which refuses a result whose
`json_bytes` or `render_text` exceeds `max_result_bytes`. `seat.checked` now applies that same check, using
`mineworld_agent.models`' mcp-free `json_bytes` and `render_text` against `PlayerConfig().max_result_bytes`, to every
result (join, observe, each act, leave). An over-cap result fails A5a, naming the tool and both sizes. Test:
`test_a_view_over_the_adapters_byte_cap_is_refused` takes a real view of the BR-1 fixture world, which fits the default
cap, and shows the same view refused under a 200 B cap. Item 2 (LOW): PROTOCOL.md §5.2's A5a row is now headed
"server and agent-library seat", and it states the size check. Branch `fix/onboarding-seat-byte-cap`.

**Second round (red-team review of #632, `_reviews/632-20261130.md`).** Three mutations survived the first test.
Fixes: (a) on the real view, a cap equal to the larger size passes and one byte less fails with both sizes named. The
review suggested asserting at min(json, text); on one result that cap always fails, because the larger size exceeds
it. So the smaller size's comparison is isolated instead: `test_each_half_of_the_byte_cap_refuses_on_its_own` measures
the text as empty, then the JSON as zero, and shows each comparison refusing alone. (b) `play()` takes `limit`;
`test_a5a_fails_naming_the_tool_whose_answer_is_over_the_cap` plays at a 64 B cap and A5a's answer names `join`.
Mutations, each reverted: dropping the text comparison, dropping the JSON comparison, and removing `checked()` from
`play()`'s join are all killed. Local: `pytest tools/onboarding` (real_binary) 76 passed, 1 deselected;
`test_mcp_confined.py` 4 passed; ruff and pyright clean.
