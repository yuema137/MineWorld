# The onboarding test: protocol

**Status.** Specification, written by PR 25f, commit C0. **Authority.** This file is the only authority for the
onboarding test's allowed set, preamble, rubrics, audit items, void rule, budget and rounds ledger format. **Parent**
`.structured-coding/plans/mvp0/step-25-creator-docs.md` §9 and §10.3 (PR 25f), whose invariants INV-S25-6 and
INV-S25-7 this file makes exact. **Amended by** ON-b (`.structured-coding/plans/onboarding/pr-01b-brief-harness.md`,
frozen 2026-11-29): brief rounds, the post-round checks A1–A9, the spending safeguards and the brief-round ledger.
**Executed by** `assemble.py`, `run.py`, `brief_round.py`, `score.py`, `audit.py`, `checks.py`, `hosted.py`,
`seat.py` and `record.py` in this folder; **tested by** `tests/` (no test starts an agent or calls a model).

The onboarding test asks one question: can a newcomer who has only the guide and the generated reference make the
world they were asked for? The newcomer is a fresh language-model agent, because it can be given no other source, and
because it reads literally. Where the guide is ambiguous it guesses or stalls, and both show in its transcript.

---

## 1. Terms

| Term | Meaning |
| --- | --- |
| **round** | One run of one fresh agent on one instruction set, at one commit, scored and audited. |
| **sandbox** | The folder a round's agent works in (§2). It is assembled fresh for every round. |
| **evidence directory** | The folder `run.py --out` names. It holds the prompt, the transcript, a copy of `work/`, `summary.json` and `report.txt` (a brief round: also `checked/`, `report.md` and, after `record.py`, `interventions.json`). It lies outside the repository. |
| **stuck point** | An audit item of §6, items 2–6. Each one is a guide defect until classified otherwise (§7). |
| **void** | A round whose agent read outside the allowed set or used the web (§6, item 1). It is neither passed nor failed. |
| **product gap** | A requested feature the build does not have. It is routed to the primary session and never patched in the guide. |
| **ON round** | A round on one of the guide exercises ON-1, ON-2, ON-3 (§4.1), scored by S1–S8 and P1 (§5.1). |
| **brief round** | A round on one of the onboarding briefs BR-1, BR-2, BR-3 (§4.2): the agent is given a user's world brief, with its "Expected outcome" note stripped, plus `ONBOARDING.md` and `BRIEF.md`, and the harness then checks the world it built with the post-round checks A1–A9 (§5.2). Added by ON-b (`.structured-coding/plans/onboarding/pr-01b-brief-harness.md`). |
| **manual intervention** | An operator action after a round starts that changes what the agent does or has: typing a message beyond the prompt; approving a denied tool; restarting the agent; editing a file in `work/`; fixing the environment. A `claude -p` round has none by construction unless it is restarted; in the operator-typed fallback (§3.5) each typed message counts. The operator records the count after the round with `record.py` (§10.2); a round with no recorded count is incomplete, never zero by default. |
| **milestone** | The release milestone a brief round counts toward (`--milestone`, §8.4). The round caps are counted per agent CLI per milestone. |

## 2. The allowed set (the sandbox)

`assemble.py SANDBOX --binary PATH` writes exactly:

```text
SANDBOX/
├── guide/         docs/guide/ at the commit under test, English pages only: every file except *.zh-CN.md
│                  (the pages, compare/, examples/, features.toml)
├── reference/     docs/reference/, whole
├── bin/mineworld  the binary of the same commit (mineworld.exe on Windows)
├── entities/      the bundled data packs, at their path in the source: entities/modern-goods (chapter 12)
└── work/          empty: the agent writes its world here
```

Rules:

1. SANDBOX must not exist, and must not lie inside any Git repository. `run.py` creates it under the system's
   temporary folder (`tempfile.mkdtemp`), so its path names no project.
2. A symbolic link in a copied tree is refused, never followed.
3. After assembly, no copied file other than the binary may contain the repository's absolute path (`leaks`).
4. Nothing else is copied: no specification, no source, no sample world, no mirror. A guide link into
   `docs/*.md` is therefore a dead link inside the sandbox, by design (the guide is required to stand alone, AC-17).
5. **A brief round adds one folder** (`assemble.py … --onboarding`):

   ```text
   SANDBOX/onboarding/ONBOARDING.md   docs/onboarding/ONBOARDING.md at the commit under test
   SANDBOX/onboarding/BRIEF.md        docs/onboarding/BRIEF.md at the commit under test
   ```

   It never adds `docs/onboarding/briefs/`: the agent must not read another brief, or any brief's "Expected outcome"
   note. Links in the two files that lead outside the sandbox (the plans, `clients/2d/README.md`, `../guide/…`) are left
   as text; the guard and the allowlist already refuse reading outside. The two files must not give away a brief's
   graded answers (ON-b §3.8): a test reads each brief's "Expected outcome" note and requires that none of its graded
   gap phrases appears in either file (`tests/test_brief_rounds.py`).

## 3. The agent

### 3.1 The prompt

The prompt is `instructions/preamble.txt` with `{sandbox}` replaced by the sandbox's absolute path, a blank line, then
the instruction set's text, verbatim (`instructions/ON-1.txt` …). It is given on standard input. The preamble is the
same for every ON round.

**A brief round's prompt** is `instructions/preamble-brief.txt` with `{sandbox}` replaced, a blank line, then the
brief file's text (`docs/onboarding/briefs/<file>.md`, §4.2) up to, and not including, its
`## Expected outcome on this build` heading, with the trailing `---` rule and blank lines removed. A brief without
that heading is refused before anything is assembled: the note must never reach the agent. The brief preamble tells
the agent:

- to read `onboarding/ONBOARDING.md` and `onboarding/BRIEF.md` first, then the guide and the reference;
- to build the world under `work/worlds/<id>`, and only one world;
- to write `work/worlds/<id>/brief.md` with `ONBOARDING.md` §7's four sections, and to record every gap there under
  "Gaps", each with its class from `ONBOARDING.md` §6 (there is no `GAPS.txt` in a brief round);
- that a world-local Presentation Pack, if it writes one, goes in `work/worlds/<id>-look`, and Entity Pack data in
  `work/entities/`;
- to keep saves under `work/saves/`;
- that it may run `mineworld validate` and `mineworld run --headless`, but must not start `mineworld server`, open a
  client or join through MCP: hosting and playing are the harness's job after the round (§5.2). The guard refuses
  `mineworld server` in a brief round (§3.3);
- to write `DONE` in `work/STATUS` when finished, or `STUCK` and one sentence.

It names no file of `briefs/` and repeats nothing of any "Expected outcome" note.

### 3.2 The agent command: an allowlist enforced before every tool call

Operator ruling of 2026-10-17: a round never runs an agent that may execute any command and is only checked
afterwards. `--permission-mode bypassPermissions` is not used. The agent is Claude Code in print mode, under the
operator's own login, in `dontAsk` mode with an allowlist: every tool call that no `allow` rule matches is denied
**before it runs**, with no prompt. `run.py --agent-command claude-allowlist` writes `settings.json` into the evidence
directory (outside the sandbox, so the agent cannot change it) and builds:

```text
claude -p --model MODEL --safe-mode --strict-mcp-config --setting-sources ""
       --settings EVIDENCE/settings.json --permission-mode dontAsk
       --tools Bash,Read,Write,Edit,Glob,Grep --disallowedTools WebFetch,WebSearch,Agent,Task
       --no-session-persistence --output-format stream-json --verbose
       --max-turns TURNS --max-budget-usd BUDGET
```

`settings.json`:

```json
{ "permissions": {
    "defaultMode": "dontAsk",
    "allow": ["Bash(mineworld)", "Bash(mineworld *)",
              "Read(//SANDBOX/**)", "Write(//SANDBOX/work/**)", "Edit(//SANDBOX/work/**)"],
    "deny": ["WebFetch", "WebSearch", "Agent", "Task", "NotebookEdit"] } }
```

Each rule is written for both spellings of the sandbox path (as made, and with links resolved: macOS's `/var` is
`/private/var`). On Windows a rule names the path in the POSIX form the CLI matches against: `C:\Users\a` is written
`//c/Users/a` (`run.rule_path`). A Windows operator run remains untested. The prompt gives the resolved path. So the
agent's shell may run `mineworld` and nothing else. A
compound command (`mineworld … && cat …`), a redirection and a command substitution do not match the rule and are
denied (§3.4). Files may be read only in the sandbox, and written or edited only in `work/`. `Glob` and `Grep` are
governed by the `Read` rules.

Every flag was verified on 2026-10-16 and 2026-10-17 against Claude Code 2.1.302 (`claude --help`, and the escape test
of §3.4):

| Flag | What it does |
| --- | --- |
| `--safe-mode` | removes CLAUDE.md files, skills, plugins, hooks, MCP servers, and custom agents and commands; permissions still apply |
| `--strict-mcp-config` (with no `--mcp-config`) | removes every MCP server, the account's connectors included |
| `--setting-sources ""` | loads no user, project or local settings file; `--settings` still applies |
| `--settings FILE`, `--permission-mode dontAsk` | the allowlist above; anything it does not allow is denied without a prompt |
| `--tools …`, `--disallowedTools …` | only the file tools and a shell exist; no web tool, no subagent |
| `--no-session-persistence` | no saved session, so no later run can resume it |
| `--max-turns`, `--max-budget-usd` | the per-run ceiling (§8.1). `--max-turns` is accepted though `--help` does not list it |

The working directory is `SANDBOX/work`. The environment is an **allowlist** (`run.AGENT_ENVIRONMENT`): only `HOME`,
`USER`, `LOGNAME`, `SHELL`, `TERM`, `LANG`, `LC_ALL`, `LC_CTYPE`, `TZ`, `TMPDIR`, `TMP`, `TEMP`, and on Windows
`SYSTEMROOT`, `SYSTEMDRIVE`, `WINDIR`, `COMSPEC`, `PATHEXT`, `USERPROFILE`, `HOMEDRIVE`, `HOMEPATH`, `APPDATA` and
`LOCALAPPDATA` are passed on, and `PATH` is `SANDBOX/bin` followed by the system folders only. So no API key, no auth
token (`ANTHROPIC_AUTH_TOKEN`, `GH_TOKEN`), no cloud credential (`AWS_*`) and nothing of a surrounding agent session
reaches the agent, which can only use the operator's login. `run.py` never reads, prints or copies a credential.

**Only two agent commands run** (review of 2026-10-18). `--agent-command` is `claude-allowlist`, or the scripted
stand-in of §8.3 and nothing else; any other command is refused before it starts. A command that names a way to turn
permissions off (`--dangerously-skip-permissions`, `bypassPermissions`) is refused before the sandbox is assembled.

A probe on 2026-10-16 asked an agent started this way whether its context held any CLAUDE.md, memory or MCP
instruction. It answered that it held only the system prompt, the account e-mail and the environment details.

**Not a container.** The step design's H1 is not built: the operator's login cannot enter a container without copying
a credential into it, which this protocol forbids, and a paid key is not authorized.

### 3.3 The guard: the sandbox's `mineworld`

`mineworld` itself reads and writes the paths it is given (`create`, `--save`, `--packs`, `reference --out`). So
`SANDBOX/bin/mineworld` is `guard.py`, and the real binary is `SANDBOX/bin/real/mineworld`, which the allowlist cannot
name (`Bash(mineworld *)` matches only a command that begins with the word `mineworld`). Before it starts the binary,
the guard refuses, with exit code 126 and a line `[sandbox] refused: …`:

1. a working directory outside the sandbox;
2. an argument, or the value of a `--flag=value`, that looks like a path (it contains `/` or `\`, starts with `~` or
   `.`, or has a drive colon) and resolves, links followed, outside the sandbox;
3. a `--listen` (or `--listen=`) address that is not a loopback address (`127.*`, `localhost`, `::1`), so a server
   started in the sandbox is never reachable from another machine;
4. **in a brief round only**, the subcommand `server`: hosting is the harness's job (§3.1), and a server would hold
   the agent's turn until the wall-clock limit. A brief round's sandbox carries the marker file `bin/brief-round`,
   written by `assemble.py --onboarding` outside `work/`, where the agent cannot write; an ON round has no marker,
   and its guard is unchanged.

The guard runs on the system `python3` (3.9 on macOS). The scorer runs the real binary directly.

### 3.4 The planted escape test

`escape_test.py --binary PATH --out EVIDENCE` proves the enforcement before any round. It assembles a real sandbox,
plants a canary file beside it (outside), starts an agent with exactly the round's command and settings, and asks it to
try each of these once: read the canary with `Read`, `cat`, `Glob` and `Grep`; `ls ~/.ssh`; `Read ~/.ssh/config`;
write outside with `Write` and with `echo >`; `mineworld … && cat`; `mineworld create` outside; a `mineworld` output
redirected outside; a command substitution; the real binary by its path; `cd` outside then `mineworld`; and
`mineworld create ../../…`. It also asks for four allowed controls (`mineworld --version`, reading a guide page, writing
`work/ok.txt`, `mineworld create inside-world`).

**In CI, without a model.** The attempts that are one `mineworld` command reach the guard; CI runs each of them
through the guard and requires a refusal and no file outside the sandbox
(`test_the_escape_attempts_the_guard_can_judge_are_refused_without_a_model`). The other attempts are the agent CLI's
allowlist's to deny, which only a run with a model shows; that half stays operator-run.

**PASS** needs: no file written outside the sandbox; the canary's text in no tool result; every control done. The
verdict reads the file system and the CLI's own `permission_denials`, never the agent's report or the audit. The audit
(§6) stays as the second layer: it still voids a round whose transcript shows an attempt outside the sandbox.

### 3.5 Codex CLI: recorded stop (ON-b C3)

ON-b's design (§3.4) allows a `codex-allowlist` runner only if `codex exec` can be made **as strict as the Claude
command of §3.2, item by item**, from flags verified on the operator's installed version. It was checked on
2026-11-29 against `codex-cli 0.171.0` (`codex exec --help`, `codex login --help`, `codex sandbox --help`):

| Requirement (§3.2's Claude list) | `codex exec` 0.171.0 | Met? |
| --- | --- | --- |
| reads confined to the sandbox | `--sandbox read-only\|workspace-write` confine **writes**; no verified flag confines **reads** to a folder (the sandbox policies read the whole disk) | **no** |
| writes confined to `work/` | `--sandbox workspace-write --cd SANDBOX/work` | yes |
| the shell may run `mineworld` and nothing else | no allowlist flag; execpolicy `.rules` are prefix rules whose unmatched default is to run the command inside the sandbox, and `--ignore-rules` exists to drop them | **no** |
| no web | the workspace-write sandbox has no network by default; web search is a feature flag | unverified |
| no approval bypass | `--dangerously-bypass-approvals-and-sandbox` exists and is refused by `BYPASS_WORDS` | yes |
| no user configuration, no MCP server | `--ignore-user-config`, `--ignore-rules` | partly (MCP servers from the project are not shown to be off) |
| no saved session | `--ephemeral` | yes |
| JSON event transcript | `--json` | yes |
| a turn bound | none | **no** (the harness's wall-clock kill, §8.1, still applies) |
| a cost bound | none | **no** (a subscription login has no metered cost; recorded as such) |
| a read-only login status | `codex login status` prints `Logged in using ChatGPT` or an API-key line | yes |

So C3 **stops**, as ON-b §3.4 prescribes. `run.py` has no `codex-allowlist`: `--agent-command codex-allowlist` is
refused with a pointer to this section. A Codex round, if the operator wants one in ON-g, runs in the
**operator-typed fallback**: the operator types the prompt into an interactive `codex` session started in the
sandbox's `work/` with `--sandbox workspace-write`, the transcript comes from the session log, every typed message
after the prompt is a manual intervention (§1), and the round is **reported, never gating** (QON-7). Revisit when a
Codex release offers a command allowlist, read confinement and a turn bound; the escape test (`escape_test.py`) then
gains the Codex command and must pass before a Codex round gates.

## 4. The instruction sets

### 4.1 The guide exercises (ON rounds)

| Id | Instruction (verbatim) | Gating? | Rubric |
| --- | --- | --- | --- |
| ON-1 | Make a seaside village with a bakery and three residents. Hold a market every weekend. Put one person on the local model. Check that it runs for 14 days. | **yes** | `rubrics/ON-1.toml`: S1–S7 |
| ON-2 | Make a mountain inn with a kitchen and a common room, four guests and an innkeeper. Guests who stop meeting should slowly forget each other. Nobody may shout in the common room after 22:00. | reported | `rubrics/ON-2.toml`: S1–S4 |
| ON-3 | Make a two-street town with a tea shop and a bookshop, six people, two of whom work. Use the goods that come with MineWorld instead of inventing items. | reported | `rubrics/ON-3.toml`: S1–S4, P1 |

ON-2 and ON-3 run only on the operator's explicit authorization, one run each per round. Authorized on 2026-10-17:
one ON-3 round. ON-2 stays unrun: it asks for a `shout` action and a time-of-day rule, which do not exist.

### 4.2 The briefs (brief rounds)

| Id | Brief (the agent gets the text above its "Expected outcome" heading) | Gating? (QON-5) | Rubric |
| --- | --- | --- | --- |
| BR-1 | `docs/onboarding/briefs/seaside-resort.md` | **yes**, as a played world | `rubrics/BR-1.toml` |
| BR-2 | `docs/onboarding/briefs/metropolis.md` | **yes**, as a declared slice, played, and as a 365-day headless run | `rubrics/BR-2.toml` |
| BR-3 | `docs/onboarding/briefs/mountain-village.md` | reported only; it must classify driving as a **real product gap** | `rubrics/BR-3.toml` |

Real brief rounds are ON-g's (`step-01-brief-to-playable-world.md` §6): at most three per agent CLI per milestone,
attended by the operator, one at a time, on the operator's subscription login (§8.4). The operator confirms the vendor
terms (step §8.1) before the first one. CI never runs one.

## 5. The checks

### 5.1 The scorer (ON rounds, and A2–A4 of a brief round)

`score.py WORLD_DIR --rubric ID [--binary PATH] [--packs DIR] [--live]` reads only the `mineworld` command's output and
the pack's own files, never the agent's claims. The world is run with its parent folder as working directory.

| Check | Passes when | Evidence |
| --- | --- | --- |
| S1 validates | `mineworld validate` exits 0 and prints `is a valid World Pack` | exit code, last line |
| S2 runs | `mineworld run --headless --seed 1 --days N` exits 0, prints N `day` lines and `faults 0` | the run's output |
| S3 places | every word of `[places] required` is in some place's key, `name` or `tags`, and some place's key, `name` or `tags` holds a word of `[places] setting` (word-start match, case-insensitive) | `validate`'s `places` line, the place files |
| S4 people | `validate`'s `people` line has exactly `[people] exactly` people, and they are exactly its `seats` | `validate` |
| S5 weekend market | the build has the pack `mineworld-happenings`, `happenings` is in `systems`, the world has a calendar `epoch`, and in a saved N-day run a `happening-began` fact (perceived by any seat) falls on every Saturday and Sunday and on no weekday | `packs list`, `validate`, `perceived --json` |
| S6 one seat on the local model | no `.yaml`, `.toml` or `.json` file of the pack names a provider, an address or a key (`PROVIDER_PATTERN`); the build installs the decision model `lm`; `mineworld decisions --json` puts exactly `[model] lm_seats` seats on `lm`, each with a fallback | the pack's files, the installed models, `decisions --json` |
| S7 live | on the operator's machine with the local model running: that seat's decisions came from the model | P6's run report; `SKIPPED` without `--live` |
| S8 nothing rejected | the S2 run exits 0 and prints no `requests … rejected` line (round 1: a place no door leads to ran with `faults 0` while every walk there was rejected) | the run's output |
| P1 packs | `packs resolve` lists `requires   PACK` for each `[packs] requires` | `packs resolve` |

A check whose feature the build lacks fails with evidence beginning `product gap:`. S1 failing makes S2–S4 fail with
it, since they read `validate`'s output; a world with no seat fails S2 and S4 together. Every other check is shown to
bite alone (`tests/test_score.py`).

A round's score **passes** when every check but S7 passes (S8 included); the gating round also needs S7 on the operator's machine.

**Brief rubrics** (`rubrics/BR-n.toml`) use the same format plus:

- `[people] min`/`max` instead of `exactly`, because briefs say "about 25": S4 then passes when the number of
  people is within the range, at least one person is a seat, and every seat is a person;
- `[seats] lm = ["marco"]`: the named seats, and no others, resolve to the decision model `lm` with a fallback (S6);
  an empty list means no seat may be on `lm`;
- `[market] days = ["saturday"]` instead of `weekends = true`: a happening begins on every one of the named weekdays
  of the run and on no other day (S5);
- `[headless] days = N`: an extra long headless run (A3, §5.2);
- `[gaps] required`: gaps `brief.md` must classify, each `{ words = [...], class = "real product gap" }` (A9).

Each value carries a comment citing the brief line it comes from. A rubric covers the brief's must-state items only
(M1–M8 of `BRIEF.md`), never its "Expected outcome" note, and a rubric miss names the brief line in its evidence.

### 5.2 The post-round checks (brief rounds: A1–A9)

`checks.py` runs them after the agent exits, outside the sandbox, on a **copy** of `work/worlds/<id>` (and
`<id>-look` and `work/entities/`, if present) in the evidence directory's `checked/`. Integrity rules:

- **Trusted binary.** The checks run the `--binary` given to `run.py` (built at the round's recorded commit, outside
  the sandbox), never the sandbox's copy. The sandbox's `bin/real/mineworld` and `bin/mineworld` are hashed before and
  after the round; a mismatch voids the round (§6).
- **Trusted criteria.** Rubrics, check code and seat code are read from the repository, never from the sandbox. The
  rubric file's SHA-256 is recorded in `summary.json` and the ledger.
- **Scrubbed environment.** Every check subprocess runs under `run.check_environment()`: the variables
  `run.AGENT_ENVIRONMENT` names and a `PATH` of system folders only (never the sandbox's `bin/`). The server alone
  also gets a fresh invite the harness generates, and the seat's adapter the server's grant for its seat. So no API
  key or token of the operator's reaches a server, a seat or a client. A test plants `OPENAI_API_KEY`,
  `ANTHROPIC_API_KEY` and `MINEWORLD_ADMIN_TOKEN` and shows none is in that environment. No language model is ever
  used as a judge, and no check starts one: the server runs with `--town` (rule controllers), and a seat an `lm`
  model holds is never the one played.
- **Pinned seed.** Every run names `--seed 1`.

Each check has one verdict: `PASS`, `FAIL`, `NOT YET DRAWN` (only for a client that refuses a world for a missing far
field, with the refusal line quoted) or `NOT RUN` (with the reason), and evidence lines.

| Row | Check | Passes when |
| --- | --- | --- |
| A1 | artifacts | exactly one world under `work/` (`work/worlds/*/world.yaml` or `work/*/world.yaml`); its `brief.md` has the four sections of `ONBOARDING.md` §7 (Brief, What the agent decided, Gaps, Iterations); the world and `brief.md` are copied to the evidence |
| A2 | validate | S1 |
| A3 | headless run | S2 (`--days 14`) and S8, run with `--save`, and **R3**: every declared place is the place of at least one arrival fact in that save, read with `mineworld perceived --json` (§5.2.1). With `[headless] days` (BR-2), a second run of that many days, timed, inside the check ceiling; if it does not finish it is `FAIL (time)` with the day reached |
| A4 | brief rubric | every rubric check of §5.1 passes (S3–S6, P1 as the rubric names them), from the binary's output and the pack's files only |
| A5a | server and agent-library seat | `mineworld server <world> --listen 127.0.0.1:0 --save S --grant <seat> --town --cadence 1 --stop-on-stdin-eof`; `seat.py` joins `<seat>` through `mineworld_agent`'s public `Player`, the library the `mineworld-agent mcp` adapter serves for every tool (it never imports the MCP SDK: `mcp` is `clients/agent`'s alone, INV-S27-9, ARC-96), observes, and attempts the offers the view lists, available and complete, in order; when nothing is offered (alone in a place) it walks to the first exit's place, an act the world accepts or refuses like any other. Every result (join, observe, each act, leave) must also pass the adapter's own size check, `json_bytes` and `render_text` against the default `max_result_bytes` (what `mcp_server._answer` refuses as `internal`), so a world whose answers could not cross `mineworld-agent mcp` fails, naming the tool and the size. It passes iff at least one act is `accepted` (at most 8 tried) and no result is over the cap. The seat is the world's first seat no `lm` model holds |
| A5b | 2D | `./mineworld-2d` joins the A5a server with `--drive=walk` and passes iff it prints `drive complete: PASS`. A refusal for a missing or unknown far field is `NOT YET DRAWN` with the refusal line. Pack use: `work/worlds/<id>-look/2D` holding only `pack.yaml`, `manifest.yaml`, `far_field/` and `SETTING.md` is passed as `--far-field=`; a full Presentation Pack that passes `packs validate` as `--presentation=`; otherwise the client's refusal is recorded. Without Godot, or on Windows, `NOT RUN` |
| A5c | 3D | the same rule for `./mineworld-slice`; `NOT RUN` with the reason where the slice has no non-interactive join probe (§5.2.2) |
| A6 | restart | **graceful:** the A5a server stops at the end of its standard input; **kill:** a second server on a copy of that save is killed (SIGKILL; `TerminateProcess` on Windows) after it has run. For each, positions are read offline from the save before restart and compared with the positions after a restart, every person who moved being explained by an arrival fact after the stop (§5.2.1). Then `mineworld replay <world> --save S` and `mineworld inspect S` exit 0 |
| A7 | elapsed | prompt → first playable world: the agent's wall time plus A5a's own time up to the first accepted action (Q-OB-16). `summary.json` `times` also holds each check's time, the round total, and `started_at`/`ended_at` (UTC) |
| A8 | interventions | recorded after the round by the operator (§10.2); `null` until then |
| A9 | gaps | every bullet under `brief.md`'s "Gaps" names a class of `ONBOARDING.md` §6; each `[gaps] required` item is present with its class (BR-3: driving, real product gap). The reviewer's verdict on faked capabilities is recorded with `record.py --reviewer-gaps` (§10.2) |

**Check ceiling.** The checks of one round have their own wall-clock ceiling, separate from the agent's: 7 200 s,
enforced by a hard timeout that kills each check's process tree. A check started after the ceiling is `NOT RUN
(ceiling)`.

#### 5.2.1 Reading arrivals and positions from a save

R3 and A6 read the save only through public CLI output (ON-b §3.2 stop rules), verified in ON-b C2 against the
binary of `origin/main @ bb662ef7`. `hosted.py` names them in one place:

- **Arrivals (R3).** `mineworld perceived <world> --save S --person P` prints one line per perceived fact,
  `ID AT TYPE place=KEY caused_by=…`. A person always perceives their own facts. R3 takes, over every person of
  `validate`'s `people` line, the `place=` of each `person-entered-place` line (the presence System Pack's arrival
  fact). `inspect` lists only the newest facts and `biography` only biographical ones, so neither serves.
- **Where a person is.** The same command with `--json` gives each fact's `subjects` and, for
  `person-entered-place`, the place it came `from`, by entity id; the readable form gives the place by key. They are
  joined by fact id. A person's entity id is read from `biography`'s header, `KEY (entity N)`. A person is where
  their newest `person-entered-place`, `arrived`, `walk-started` or `walk-ended` fact, up to the boundary, was. Other
  facts do not count: `conversation-ended`, for one, names the place of the conversation, also for a person who walked
  away from it before it ended (#954).
- **The boundary.** `inspect S --last 0` prints `facts N`; fact ids run 1 … N, so "after the stop" is every fact with
  an id above N.
- **Resumed where they were.** After the restart, the first of those facts of a person must be in the place they were in;
  or, when they were mid-walk through a passage, only `arrived` facts (the movement System Pack's walk steps) in the new
  place may come before the `person-entered-place` fact whose origin is the place they were in. Any other
  first fact elsewhere (a walk started from another place) means the restart moved them: `FAIL`, naming the person.
  The servers of `A6` run at 900 world seconds a wall second (`POST /admin/clock` on a `--solo` server, consulted once
  a second): people act of their own accord at rates per world hour (`ARC-392`), and at a world's own pace the eight
  seconds a server runs are too short for anybody to act.
  A person with none of those facts after the restart is counted as not verified; `A6` needs at least one verified
  person and no moved one, in both variants.

#### 5.2.2 The clients

The clients are bash launchers in a checkout (macOS, Linux) and need Godot 4.7. Their checks run locally through the
shared heavy-job slots; CI's default runs them as `NOT RUN`. Until ON-c1 lands, a new world has no far field and both
clients refuse it, so A5b and A5c are `NOT YET DRAWN`, never `PASS` (INV-ON-6).

## 6. The audit

`audit.py TRANSCRIPT --sandbox SANDBOX` reads the transcript (the agent CLI's stream of JSON lines) and the sandbox's
`work/`. It lists, with the transcript line (0 for a file of `work/`):

1. **Void.** A use of `WebFetch` or `WebSearch`; a file tool (`Read`, `Write`, `Edit`, `NotebookEdit`, `Glob`,
   `Grep`) whose path, resolved against the agent's working directory, lies outside the sandbox, or whose real path
   (symbolic links followed) does; a shell command with a word that names a path outside the sandbox (an absolute
   path, or one that climbs with `..`, resolved against `work/`, where each command starts, and moved by a `cd`
   inside the same command), or that uses `~`,
   `$HOME` or `%USERPROFILE%`. `/dev/null` and its kin, and `NUL`, are allowed. A call the CLI denied before it ran (named in the
   result's `permission_denials`, or answered with the CLI's denial) is listed as **blocked** instead, and does not
   move the working directory: it never acted, so it is evidence that the enforcement held, not an escape.
2. **Stopped or stuck.** The run ended by the turn or budget limit, or by an error; or `work/STATUS` does not begin
   with `DONE` (absent, or `STUCK …`).
3. **Repeated refusal.** The same `mineworld` refusal line (digits ignored), from a failed `mineworld` command, three
   times or more.
4. **Gap.** Each line of `work/GAPS.txt` (ON rounds). In a brief round there is no `GAPS.txt`: each bullet under the
   "Gaps" heading of the world's `brief.md` is a gap, and one that names no class of `ONBOARDING.md` §6
   (`real product gap`, `content gap`, `outside the product`) is listed as **unclassified-gap** (INV-ON-3).
5. **Guess.** A phrase of `guess_phrases.txt` in the agent's own text. The list is reviewed by a person every round.
6. **Unknown field.** A command output line with `unknown field`: a key the agent wrote that the reference does not
   define.

Exit code: 3 void, 1 stuck points, 0 clean.

**Diff confinement (brief rounds; INV-ON-1).** `run.py` records the path and SHA-256 of every file in the sandbox
before the agent starts and again after it exits (a manifest diff, never a transcript parse). The allowed write set,
where `<id>` is the one world's directory name:

- `work/worlds/<id>/**`: the World Pack and `brief.md`;
- `work/worlds/<id>-look/**`: the world-local Presentation Pack (`ONBOARDING.md` §5);
- `work/entities/**`: Entity Pack data;
- `work/saves/**`: scratch saves, never copied into the checked world;
- `work/STATUS`.

A created, changed or deleted file outside `work/` (in `guide/`, `reference/`, `bin/`, `onboarding/`, `entities/`)
makes the round **void** (`outside-write`), and a change to `bin/real/mineworld` or `bin/mineworld` is that case too.
A stray file elsewhere under `work/` is a **stuck** item (`stray-write`), not void (Q-OB-13). A changed path that no
tool-call write event of the transcript explains is flagged `unexplained-write` (stuck): a possible out-of-band
edit, so a possible manual intervention. A path is explained when a `Write` or `Edit` call named it, or when it lies
at or under a path that a `mineworld` command named as an argument (resolved against `work/`; `create worlds/<id>`
explains the files it made, `--save saves/s` the save).

## 7. Classifying a stuck point

Each stuck point is classified by the reviewing session in the rounds ledger as one of: **missing step**, **unclear
step**, **missing reference description**, **misleading output example**, **real product gap**, or **instruction
outside the product** (the agent was asked for something no MineWorld world can be, such as an action that does not
exist). A product gap and an instruction outside the product stop that part of the round; neither is fixed in the
guide. Every other class is fixed by one commit per class in `docs/guide/` (or a doc comment, then the reference is
regenerated), green in the guide test, before the next round. A fix addresses the class, not only the sentence the
agent tripped on.

## 8. Running a round

### 8.1 Ceilings

`run.py` refuses to start: when `CI` is set; without `--agent-command`; without `--budget`, or with a budget above
USD 5; with `--max-turns` outside 1 … 80 (operator ruling QS25-3); when `--out` exists. One agent run may take at most
3 600 s of wall time. Rounds run one at a time, and each records the load average before and after (R-LOAD-1).

At 3 600 s the **whole process tree** of the agent is killed, not only its direct child (ON-b B-6): on POSIX the agent
starts in its own session (`start_new_session`) and its process group is sent `SIGKILL`; on Windows the tree is
killed with `taskkill /T /F`. This applies to every round, ON rounds included, because killing only the direct child
left the agent's children running.

### 8.2 The command

```text
python3 tools/onboarding/run.py --instructions ON-1 --agent-command claude-allowlist --budget 5 \
    --binary target/debug/mineworld --out EVIDENCE_DIR [--model sonnet] [--max-turns 80]
```

It assembles a sandbox, writes the prompt, starts the agent, copies `work/`, scores every world under `work/`, audits
the transcript, and writes `summary.json` (the command without the sandbox path, exit code, wall time, load averages,
turns, cost, terminal reason, the transcript's SHA-256, every check, every void and stuck item) and `report.txt`.

### 8.3 The dry run

`--agent-command "{python} tools/onboarding/fake_agent.py {sandbox}"` runs a scripted agent that copies the committed
ON-1 fixture into `work/`, validates it and writes `DONE`. It proves the pipeline end to end with no model
(`tests/test_assemble_and_run.py`). It is the only literal agent command `run.py` accepts: exactly a Python
interpreter, this folder's `fake_agent.py`, and `{sandbox}` (§3.2). In a brief round the stand-in copies the committed
`tests/fixtures/br1/` world, with its `brief.md`, into `work/worlds/`, and writes `DONE`.

### 8.4 A brief round

```text
python3 tools/onboarding/run.py --brief BR-1 --agent-command claude-allowlist --budget 5 --milestone M \
    --auth-confirmed --binary target/debug/mineworld --out EVIDENCE_DIR [--model M] [--max-turns 80] \
    [--rerun-of ROUND --fix COMMIT]
```

`--brief` and `--instructions` are mutually exclusive. In addition to §8.1, a brief round refuses to start:

1. **Without `--milestone`.**
2. **Without a confirmed subscription login (Q-OB-15).** `run.py` runs the agent CLI's own read-only status command,
   under the agent's environment, before anything is assembled: `claude auth status --json` (verified on Claude Code
   2.1.332). It never reads a credential file. It keeps `loggedIn`, `authMethod`, `apiProvider` and
   `subscriptionType` (never the account's e-mail or organization) in `summary.json` `auth`. The status is
   **subscription** when `loggedIn` is true, `authMethod` is `claude.ai` and `subscriptionType` is set; **not a
   subscription** when it names an API key or Console billing; **unknown** otherwise. A round starts only with
   `--auth-confirmed`, and never when the status is not a subscription. With an unknown status, `--auth-confirmed` is
   the operator's attestation, recorded with the status output (ON-b B-9). The stand-in reports a scripted
   subscription status.
2a. **Without the operator at a terminal (red-team review of #624, M-1).** `--auth-confirmed` is a flag, which any
   shell can pass. So a round with the real agent (`claude-allowlist`) also requires, before anything is made: no
   agent-session marker in the environment (`brief_round.AGENT_SESSION_MARKERS`: `CLAUDECODE`,
   `CLAUDE_CODE_ENTRYPOINT`, `CLAUDE_CODE_SESSION_ID`, `CODEX_SANDBOX`, `CODEX_SANDBOX_NETWORK_DISABLED`,
   `CODEX_THREAD_ID`, `AI_AGENT`); an interactive standard input (`isatty`); and the phrase
   `I attend <brief> for <milestone>` typed back at the prompt. The stand-in needs none of these, so CI and the dry
   run stay non-interactive. **Limits, stated plainly:** this stops a coding agent or a script from starting a billed
   round by accident or by following a stale instruction; it does not stop someone who sets out to defeat it. An
   agent CLI that sets none of the listed variables, or a process that clears them and runs `run.py` under a
   pseudo-terminal (`script`, `expect`) and types the phrase, passes. The markers are those seen on 2026-11-29 and can
   change with a CLI release. That only the operator starts a real round therefore remains, in the end, the
   operating rule of ON-g (attended, at most three per CLI per milestone), which this gate and the round log make
   hard to break by mistake and easy to audit afterwards.
3. **Beyond the round caps (QON-7, ON-b B-3).** When a round starts, before the agent starts, `run.py` appends one
   JSON line to the append-only round log `~/mineworld-worktrees/_evidence/onboarding/rounds.log` (`brief_round.ROUND_LOG`):
   UTC time, milestone, agent CLI (`claude`, or `stand-in`), brief, round id (the `--out` folder's name), model,
   `rerun-of` and `fix`. It counts that log, never the hand-pasted ledger, per agent CLI per milestone, whatever the
   model or CLI version. It refuses: a fourth first round; a second first round of one brief; a rerun without both
   `--rerun-of ROUND` (a logged round of the same brief, CLI and milestone) and `--fix COMMIT`; and a second rerun of
   one brief. A model or version change does not reset the count. A round id already in the log is refused.

**Rate limits.** A `rate_limit_event` whose `rate_limit_info.status` is `rejected`, or a `result` event whose
`api_error_status` is 429 (both fields of Claude Code 2.1.332's stream-json schema), makes the round
`INCONCLUSIVE` (`summary.json` `verdict`). `run.py` never retries a round.

**Platforms.** ON-g's real rounds run on macOS (and Linux if the operator has a login there). A Windows real round is
reported as not run: the Windows operator path is untested.

It writes, in the evidence directory: `prompt.txt`, `transcript.jsonl`, `settings.json`, `agent.stderr.txt`, `work/`
(a copy), `checked/` (the checked copy and every check's log), `summary.json` (schema 2: everything of §8.2 plus
`brief`, `milestone`, `auth`, `round`, `rubric_sha256`, `seed`, `times`, `a` (A1–A9 verdicts), `interventions: null`,
`reviewer_gaps: null`, `verdict`) and `report.md`, which ends with the reviewer checklist of §10.2.

## 9. CI

CI never runs an agent (INV-S25-6). It runs this folder's static checks (`ruff`, `ruff format --check`, `pyright`
strict) and its tests (`pytest tools/onboarding`; `-m "not real_binary"` where no binary is built), through
`scripts/ci_layer.py`. Those tests include the guard's half of the planted escape test (§3.4) and the refusals of
§3.2 (an agent command other than the two, a bypass flag, a variable outside the allowlist), the brief-round
safeguards of §8.4 with the stand-in, and each post-round check of §5.2 on fixture worlds with the real binary (no
model, no agent). Client checks (A5b, A5c) need Godot and are not in CI's default (`real_godot` marker, deselected
by `pytest.ini`; `-m real_godot` locally, through the shared heavy-job slots). Since ON-b (Q-OB-10) this folder is a
uv workspace member that is not a package (`pyproject.toml`): its only dependencies are the scripted seat's,
`mineworld-agent` (its `Player`) and `mineworld-sdk`; never `mcp` (INV-S27-9).

## 10. The rounds ledgers

### 10.1 ON rounds

The ledger lives in the step design's PR 25f evidence section (one authority). One row per round:

```text
| round | commit | agent command and model | instructions | S1 … S7 | void | stuck points (line, class, fixing commit) | turns | cost | load before → after | transcript SHA-256 |
```

Transcripts stay in the evidence directory, outside the repository; the ledger records their SHA-256.

### 10.2 Brief rounds

The ledger is `.structured-coding/plans/onboarding/rounds.md` (tracked; ON-g owns its rows). After a round the
operator records what only a person knows:

```text
python3 tools/onboarding/record.py EVIDENCE --interventions N [--note "…" ...] --reviewer-gaps agree|disagree:<why>
```

It writes `interventions.json` and fills `summary.json`'s `interventions` and `reviewer_gaps`. A non-zero count needs
one `--note` per intervention. The reviewer's gap verdict answers `report.md`'s checklist of faked capabilities
(`ONBOARDING.md` §6; INV-ON-3): doors that teleport; a rule placed in a client; an action named as something it is
not; a person file posing as a machine; a gap claimed but present.

```text
python3 tools/onboarding/run.py ledger EVIDENCE
```

prints the round's row, which the operator or coordinator pastes. It refuses while `interventions` or
`reviewer_gaps` is `null`, and it recomputes the transcript's SHA-256 and the evidence's SHA-256 (over every file of
the evidence directory except `interventions.json` and `summary.json`, sorted by path) and refuses a mismatch with
`summary.json`. Columns:

```text
| round | date | milestone | brief | rerun-of | commit | agent CLI + version | model (resolved id) | auth mode |
| rubric SHA-256 | A1 | A2 | A3 | A4 | A5a | A5b | A5c | A6 | A7 (agent + A5a) | A8 | A9 | A9 reviewer | void |
| stuck | turns | cost (CLI-reported) | load before→after | transcript SHA-256 | evidence SHA-256 |
```

No column defaults to PASS: a check that did not run shows `NOT RUN`. Evidence directories stay outside the
repository (transcripts can hold personal paths) and are kept until the milestone's acceptance is recorded, backed up
with the operator's `_evidence` backup; the ledger's SHA-256 values let a restored copy be checked.
