## ARC-83 — Layer 4: the nightly workflow, its verdicts and its baselines

**Date** 2026-10-10 · **Status** decided; live from S13 PR 13c · **Approved by** the operator (13c QC-1:
`issues: write` on the report job; QC-2) and the primary session (13c QC-3 … QC-12, design freeze
2026-10-10) · **Relates to** `ARC-48`, `ARC-49`, `DEP-17`, `DEP-19`, `DEP-26`, `DEP-45`,
[`ENGINEERING_STANDARDS.md`](ENGINEERING_STANDARDS.md) §16 · **Design**
`.structured-coding/plans/mvp0/pr-13c-nightly.md`

**Problem.** `ENGINEERING_STANDARDS.md` §16's fourth layer — "long-running stability tests … can run
separately from the fastest PR loop … simulate 100 days, … restart server repeatedly, replay event log" —
did not exist: no workflow had a schedule. Four further gaps had no owner. `AC-8` was compared at 300
days in memory and 30 days saved only. A behaviour change identical on every platform passed every
check, because the towns' long-run digests were recorded in prose only. The 25 `#[ignore]`d Godot tests
and the 3D slice probes never ran in CI. Nothing sampled a commit twice, so a flaky test was invisible
until it failed a PR.

**Options considered** (design §5). Scheduling: GitHub Actions `on.schedule` with a read-only `gh api`
query for the last nightly's commit (chosen); an `actions/cache` marker; a third-party "skip if
unchanged" action; running every night regardless. Reporting: one rolling issue written by `gh` with the
automatic token (chosen); a third-party issue action or `actions/github-script`; the step summary and
GitHub's failure e-mail only (the fallback); a webhook (needs a secret); a committed status file (needs
`contents: write` on a protected branch). Flake detection: repeating the unchanged default suite on the
night's commit (chosen); `cargo-nextest` retries (a retry turns a flaky failure green); GitHub's re-run
of failed jobs; a paid flaky-test service. The restart loop: a standard-library script driving the real
binary with the repository's own Python SDK as the client (chosen); a new Rust test (it would join the
default suite); the Godot client (heavier, and `run.sh reconnect` already covers it).

**Decision.**
1. **One workflow, `.github/workflows/nightly.yml`**, separate from `ci.yml`, so that no required job
   gains a trigger and the one write permission lives in its own file. Triggers: `schedule` at
   `17 10 * * *` (10:17 UTC, off the hour and outside the operator's working day); `workflow_dispatch`
   with inputs `force` (boolean, default true) and `groups` (default `all`); and pushes to
   `scratch/**-nightly`, the only way to exercise the workflow before it exists on `main`. Concurrency
   `nightly-<ref>`, never cancelled. The jobs name layers of `scripts/ci_layer.py`, never commands
   (`I-S13-9`), and reuse `ci.yml`'s composite actions and pinned actions.
2. **The gate** (`scripts/ci_nightly.py gate`, `actions: read`). A scheduled night runs iff `main`'s head
   differs from the `head_sha` of the last `nightly.yml` run on `main` that concluded `success` or
   `failure`; with no such run it runs. A dispatch on `main` with `force=false` decides the same way;
   `force=true`, a dispatch elsewhere and a scratch push always run. Any `gh api` error runs the night,
   with the error as the reason: a needless night costs minutes, a wrongly skipped one hides a defect.
   `groups` (`parity-long`, `stability`, `clients`, `repeat`) come from the dispatch input or, on a
   scratch push, from the token before `-nightly` in the branch name when it names a group; an unknown
   group is an error, never "none".
3. **Five groups.**
   - `parity-long`: `scripts/ci_parity.py record --profile long` on `AC-8`'s four legs (the runtime image
     on Linux x86_64 and Linux arm64, natively on `macos-26` and `windows-2025`). The long record keeps
     the default profile's keys and adds `summary-1000` (memory, seed 7, 1 000 days) and `summary-300s`
     with every stored byte of a 300-day save. `[source]` names `profile long`; `compare` refuses records
     of different profiles. The default record is unchanged byte for byte. Then the comparison, and the
     baseline check of point 5.
   - `stability`, on Linux (toolchain container), macOS and Windows: `scripts/ci_stability.py restarts`
     kills and restarts `mineworld server` ten times on one save while the SDK client joins with the
     invite and asks for the `perceived` stream from the cursor it reached (a restart drops every hold
     and resume secret, `server/PROTOCOL.md` §4.2). Each cycle's oracle is the server's own `GET /status`:
     the same `instance`, a `revision` not behind the last one seen before the kill, `faults` 0; then
     `mineworld replay` of the killed save. `scripts/ci_stability.py replay` saves every world 300 days and
     replays it. CA-13's ignored test (`perceived.rs`) runs here. Scratch must be left clean.
   - `clients`: the 25 `#[ignore]`d Godot tests (`client_2d`, `client_2d_interact`,
     `client_2d_interact_stub`, `client_settings`) on all three operating systems; on Linux and macOS
     also `clients-probes` — the 3D slice's `--drive`, `--world --link` and `--world --target`, whose
     verdict is parsed (they exit 0 on failure), the protocol module's live checks, and
     `ac13_semantic_parity` over the regenerated evidence, which is judged by that test, not by a byte
     diff (the evidence holds ports and timings). Windows runs `clients` only: the probe launchers are
     bash scripts, and `clients-probes` moves onto S23 R-c's portable launcher when it merges (follow-up
     owned by S13). A windowed test that cannot show a window on one leg may be skipped there by name
     only if it passes on another leg the same night, and a coverage check refuses a test run on no leg.
     The one exception (QC-5b, primary ruling 2026-10-10): a windowed test that fails on every hosted
     leg for a recorded display reason is named in `ci_godot.py` as not run on hosted runners, reported
     in each night's notes, and carried to the operator's milestone-F hand checks; the coverage check
     accepts exactly that list, and a third name turns it red. Two tests are on it today
     (`two_d_display_settings_take_effect`, `the_language_chosen_in_2d_is_in_the_3d_clients_first_frame`).
   - `repeat`: the unchanged default suite run twice more per OS (`scripts/ci_repeat.py`), every
     repetition run even after a failure. A test that failed in one sample and passed in another of the
     same commit and OS — the two repetitions and `main`'s own push run — is a flake candidate; a test
     that failed in every sample is a failure. A repetition that failed before any test ran is
     infrastructure, never a flake.
   - `report` (below).
4. **Verdicts are PASS only on positive evidence.** Each job writes one verdict — PASS, FAIL or
   INCONCLUSIVE — from its layer's own result file and parsed sub-verdicts. A failed command inside the
   layer is FAIL; a job cancelled or timed out, a setup step that failed before the layer ran, a missing
   summary line, or a missing verdict artifact is INCONCLUSIVE. INCONCLUSIVE is red. Nothing is retried to
   green.
5. **Committed baselines, `scripts/baselines.txt`.** For every world, the long record's `summary-300`,
   `summary-1000`, `summary-300s`, `facts-300s` and `journal-300s` must equal the committed values;
   snapshots and the manifest are excluded, because they are derived storage and a storage-format change
   must not read as a behaviour change (they stay covered by cross-platform parity). A world with no
   baseline, or a baseline for a world that no longer exists, is a named FAIL. **A PR that intends to
   change a world's behaviour updates the file in the same PR, with a `reason <PR or step id>: <one line>`
   entry for each world it re-baselines** (`ci_parity.py baseline write` keeps those lines). Any
   platform's long record serves, because parity holds. A forgotten update turns the next night red with
   the world, the key, the commit range and the first differing line. The file is code for
   `ci_changes.py`.
6. **The report** (`scripts/ci_nightly.py report`): a step summary with one row per expected job, `main`'s
   own push run for the commit, flake candidates, baseline drift, and a benchmark (wall time per
   world-day per leg, 300-day save sizes, a trend over the last 14 nights). On `main` a red night opens
   one issue labelled `nightly` or comments on the open one; a green night comments and closes it. A
   scratch run whose branch ends `-issue-nightly` uses the label `nightly-scratch` instead. The job fails
   iff the night is red, so the run is red in the Actions list.
7. **Permissions.** `contents: read` by default; `gate` adds `actions: read`; `report` alone adds
   `issues: write`. The automatic `GITHUB_TOKEN` only; no secret. No `pull_request` trigger, so no fork's
   code runs with a write token; every value from a branch name, an input or a job output reaches a
   script through `env:`, never `${{ }}` inside `run:`; every action is pinned by full SHA, and
   `check_ci_pins.py` now checks that.

**Why not ourselves / why not the others.** Scheduling, reporting and process control are GitHub's and
the standard library's; the scripts are the glue the existing CI already is. A third-party action would
hold a token for a few lines of `gh`. Retries are declined because they are the defect flake detection
exists to see.

**Isolating interface.** `nightly.yml`'s triggers and the gate; the layers of `ci_layer.py`; the verdict
files; the report's last step (the issue), which can be dropped without touching the rest; `baselines.txt`
with `ci_parity.py baseline`.

**Accepted limitations.**
- The 1 000-day **saved** run and the `ASR-1` 640 MiB save-size assertion wait for S6 save retention
  (13c QC-6); until then 300 days is the saved horizon (a 1 000-day save is about 8 GB).
- No "simulate many agents" scale test: no world with many agents exists; it belongs to a performance
  lane when one does.
- Windows has no `clients-probes` until a portable launcher exists (above).
- Rendering is not judged in CI (`ARC-17`); windowed Godot tests check behaviour, not frames.
- Hosted runners only, free on a public repository (GitHub's published terms; billing cannot be read by
  the session). If the repository became private, the night would cost about 1 800 Linux-equivalent
  minutes and must shrink to Linux-only and weekly.
- GitHub disables a schedule after 60 days without repository activity; `MVP_STATUS.md`'s S13 row names
  the nightly, so a silent stop shows as a stale date.

## ARC-83 note — one memory-scale job per gate (2026-11-30)

- **Why.** Every `memory-scale-*` job was cancelled at its 240-minute cap in nightlies 46174840614 and
  46296821527, so the gates never reached a verdict. In 46296821527 one pytest run held both gates (pr-s28g §5.5).
  `test_twelve_people_for_three_hundred_days` reported FAILED after 57 min on Linux, 65 min on macOS and 46 min on
  Windows. `test_a_hundred_people_for_three_hundred_days` then ran until the cap. pytest prints a failure's
  reason only at the end of the session, so the night never said which S-n check the 12-person gate broke.
- **Change.** `ci_layer.py` has the layers `memory-scale-12` and `memory-scale-100`, one gate each (the test's
  node id, still `-m scale`). The nightly runs `memory-scale-12-<os>` (120 min) and `memory-scale-100-<os>`
  (240 min, as QS28g-2 set) on Linux, macOS and Windows. Both stay in the `memory-scale` group. The native jobs
  share one Cargo cache (`cache: memory-scale`).
- **Measured.** 12-person gate (`timings-memory-scale.json`, 46296821527):
  - Linux: run 220 s, absorb 1697 s, rebuild 1473 s, 6.0 M facts.
  - macOS: run 286 s, absorb 1801 s, rebuild 1782 s.
- **Open: the 100-person gate on Linux does not fit 240 min.** QS28g-2 puts all 100 seats in one home on Linux,
  and one process absorbs that home. The 12-person absorb ran at about 3 500 facts/s, and 100 people hold about
  8.3 times the facts. The absorb alone is therefore about 3.3 h, plus the run and the rebuilds. In 46296821527
  the gate ran 178 min on Linux without finishing. That is a question for the pr-s28g owner and the operator
  (per-block homes on Linux, a longer job, or a smaller horizon), and this note does not decide it.
  On Windows (per-block homes, parallel workers) the 100-person gate finished in about 3 h on 2026-10-28
  (40728302629). It failed there on the harness's `GetProcessMemoryInfo` argument types, which #633 fixes.
- **No silent skip (red-team nit, 2026-11-30).** The layers name node ids, not `-m scale` over the member, so
  the `memory-scale-12` layer first runs `scripts/check_scale_named.py`. It collects the member's `scale` tests
  (`pytest -m scale --collect-only`) and fails when a collected test is named by no `memory-scale-*` layer, when
  a layer names a test that is not collected, or when two layers name one test. A mutation (a third `scale`
  test) fails it by name.
- **Known red.** `ci_nightly.py` `KNOWN_REDS` holds `memory-scale-100-linux` with this note's explanation. While
  that job is not green, its row's detail starts with `known red: …`, and the summary lists it under "Known reds
  (explained, awaiting a ruling; still red)". It still counts red, and the night stays RED. The entry is removed
  when the operator rules.

## ARC-83 note — the 100-person memory-scale gate runs weekly and before every release (2026-11-30)

- **Ruling.** Operator, 2026-11-30 ("全都同意"): the S28-g 100-person gate runs weekly and before every release,
  not nightly. The nightly keeps the 12-person gate. This is recorded as an amendment in
  `.structured-coding/plans/mvp0/pr-s28g-scale-gates.md` and `step-28-shared-memory.md` (S28-g row). It replaces
  the "Open" and "Known red" items of the previous note: `KNOWN_REDS` is empty again.
- **Measured** (dispatch 46412434902, head 518c5ee3):
  - macOS (per-block, 3 workers): PASS. Test 12 216 s (run 3 101, absorb 7 739, rebuild 1 374; 47.7 M facts),
    plus a 448 s build.
  - Linux (one home) and Windows: cancelled at 240 min.
  - Linux projection: the one-home absorb alone is about 13 500 s at the measured 3 540 facts/s, about 5.1 h of
    job with the run, the rebuilds and the build.
- **Workflow.** `.github/workflows/weekly.yml` ("Weekly") holds `memory-scale-100-linux`, `-mac` and `-windows`,
  moved unchanged from the nightly except for these differences:
  - no gate job;
  - 360 minutes, GitHub's hosted-job limit, so the projected 5.1 h on Linux fits;
  - artifacts named `weekly-memory-scale-100-<os>`.
  Triggers:
  - schedule `41 3 * * 0` (Sundays 03:41 UTC);
  - `workflow_dispatch` with the boolean input `release` (the run-name then says "release gate");
  - a push to `scratch/**-weekly` for pre-merge evidence, as the nightly's scratch branches do (F-13c-8).
- **Before every release, checked.** The releaser dispatches the Weekly workflow with `release: true` on the
  commit to be tagged. `release.yml`'s `verify-tag` then refuses a tag unless that commit's newest `release: true`
  Weekly run concluded `success`.
  - `ci_release.py` `weekly_release_gate` reads `GET …/actions/workflows/weekly.yml/runs?head_sha=C` and matches
    the run-name `Weekly memory scale (release gate)` (the API's `display_title`) and the event
    `workflow_dispatch`.
  - A scheduled run or a plain dispatch does not count. A newer red or running release gate refuses even when an
    older one was green.
  - `verify-tag` gains `actions: read`. A dry run does not read the gate, as it reads no check runs.
  - Final tags only (primary ruling 2026-11-30, amending the first draft of this note): a release candidate
    (`v…-rc.N`) is not a release, and a 6-hour gate per candidate is too costly. `verify-tag` does not read the
    gate for a candidate and prints `rc: weekly gate not required`, so the exemption shows in the log. A final
    tag must have the green `release: true` run on the tagged commit.
- **Verdict and issue.** Each weekly job writes `verdict-<job>.txt` (`ci_nightly.py verdict`), and the job's
  conclusion is its layer's. A `report` job (`needs` the three jobs, `if: always()`, `issues: write`) runs
  `ci_nightly.py report --suite weekly`. That shares the nightly's code path (one `Suite` per workflow):
  - artifacts are read by `artifact_dir` and verdict files by `read_verdict`;
  - rows come from `classify_jobs`, the verdict from `red`, the table from `render_rows`, and the issue from
    `handle_issue` with `decide_issue`.
  - A red or inconclusive week on `main` opens, or comments on, the issue "Weekly memory scale is red on main"
    (label `weekly`), and a green week closes it. A scratch run opens no issue. The nightly's issue is
    unchanged.
- **Pinned.** `ci_nightly.py --self-test` checks:
  - the weekly workflow's jobs are exactly the three 100-person jobs;
  - its only schedule is one day a week;
  - it has a `release` dispatch input;
  - every weekly job runs the `memory-scale-100` layer with 360 minutes;
  - no 100-person job is in `nightly.yml` or `JOBS`.
  Planted mutations caught: a daily cron fails the schedule case; main's nightly (with the 100-person jobs)
  fails the nightly case and the `needs` case.
- **Pinned, report and release gate.**
  - `ci_nightly.py --self-test` checks that the weekly `report` job needs exactly the three jobs, always runs,
    may write issues, and runs `--suite weekly` on `weekly-*` artifacts. On planted artifacts, the weekly rows
    read `weekly-` verdicts, a missing one is INCONCLUSIVE, the week is red, a red week on main opens the weekly
    issue, and a scratch week touches none.
  - `ci_release.py --self-test` checks that a green gate passes. These are refused: none, scheduled-only,
    plain-dispatch-only, red, running, and an older green under a newer cancelled gate. A tag run without the
    gate is refused, and weekly.yml's run-name still matches. Two more cases: a release candidate does not read
    the gate (a reader that raises) and prints the exemption; a final tag prints the gate's verdict and not the
    exemption.
  - Mutations caught:
    - dropping the gate from `verify_tag` fails the tag case;
    - dropping `--suite weekly` fails the report-job case;
    - reading weekly verdicts under the nightly prefix fails two weekly-report cases.

## ARC-83 note: a skipped red night says so, and the nightly watches the weekly (2026-12-06)

**Date** 2026-12-06 · **Status** accepted. Coordinator ruling of 2026-12-06, after the audit behind #720 · **Design** `scripts/ci_nightly.py` (`report`, `check_weekly`, `weekly_overdue`)

**What the audit found.**

- The scheduled nights of 11-24 to 11-27 and 12-03 to 12-05 were skipped because main had not moved. Each followed a red real night (11-23, 12-02).
- They concluded `success` and posted nothing to #298 ("Nightly CI is red on main"). #697 already makes such a night inherit red.
- `weekly.yml`'s cron (`41 3 * * 0`) did not start a run on its first Sunday, 2026-12-06. The workflow was active and on main.
- The nightly's own cron (`17 10 * * *`) started anywhere from 08:01 to 23:25Z over two weeks, and dropped 12-01 entirely. GitHub does not guarantee schedules.

**The rules now.**

- **A skipped night that inherits red** comments on the open nightly issue, or opens it: "Nightly skipped, last real night red", with the gate's reason. A skipped night that inherits green touches no issue; the green real night already closed it.
- **Every `nightly`-labelled report checks the weekly.** It is overdue when no scheduled or dispatched weekly run on main has completed within 8 days (`WEEKLY_STALE_DAYS`). Pushes to a scratch branch, cancelled runs and runs in progress do not count.
  - An overdue weekly opens or comments on the weekly's own issue ("Weekly memory scale is red on main"), saying it is overdue and how to dispatch it.
  - **Cadence:** it comments once per fact, not once a night. Each comment carries a marker holding the last completed run's id, or `none`. A night whose last comment on the issue already carries that marker says nothing. A new weekly run, or a different reason, is said once.
- **The night's verdict is recorded apart from reporting (#721 review R1).** The `report` job runs two steps, both `if: always()`:
  1. **"Verdict of the night"** (`ci_nightly.py night-verdict`) computes the verdict before anything is reported. It writes the summary and `reports/night-verdict.json`, and exits 1 iff the night is not green.
  2. **"Report the night"** (`ci_nightly.py report`) reads that file and writes the issues. It exits 1 only when reporting failed, which it prints.
  - **What a skipped night inherits.** The gate reads the verdict step's conclusion on the commit's real night (`with_night_verdicts`, `recorded_verdict`): `success` is green, `failure` is red, and anything else is **inconclusive**. Anything else covers no such step, skipped, cancelled, and runs from before this note.
  - It never reads the run's conclusion. A green night with a failed report stays green for the skipped nights after it, and a red one stays red.
  - **An inconclusive skipped night** exits 1, says "last real night inconclusive" on #298, and is never green.
- **Order and failures (#721 review S1).** The night's own issue (#298) is written first. The weekly check runs after it, so it can never keep a red night off #298.
  - Either failure is printed and makes the `report` job red, never a silent success: a `gh` failure posting or closing #298, or a failure of the weekly check (its read or its issue).
  - When posting to #298 fails, the weekly check still runs.
- **Permissions are unchanged.** `report` already had `issues: write`.
- **Who reads it.** The coordinator reads #298 at the start of every session and after each nightly, and reports the nightly's verdict each morning they are active. There is no mention line.

**What this cannot see.** A nightly that GitHub never starts cannot report itself. The next run that does start reports what it inherits. A dropped weekly is caught by the 8-day rule.

**Tests.** `ci_nightly.py --self-test` covers:

- a skipped red night commenting on #298 first and then checking the weekly, red;
- a skipped green night touching no issue but still checking, green;
- a scratch night not checking;
- a failing weekly check leaving the #298 comment written and the report step red, on a red night and on a green one, with the verdict step unchanged;
- a failure to post to, or to close, #298 making the report step red, the weekly still checked;
- a green night whose run failed inherited green, and a red one inherited red;
- a run with no recorded verdict, a verdict step skipped or cancelled, and a run from before the step all inconclusive;
- another job's step of that name not counting;
- an inconclusive skipped night exiting 1 and posting;
- the report step with no verdict file posting the night as red;
- the workflow's verdict step named as the gate reads it, before the report step;
- the overdue marker staying the same from night to night for the same last run, and the dedupe reading the issue's last comment (or its body);
- seven `weekly_overdue` cases.

Mutations caught (18). The R1 ones:

- the run's conclusion inherited again;
- no recorded verdict read as green;
- the report step read as the verdict;
- a skipped step read as green;
- an inconclusive skipped night exiting green;
- a reporting failure changing the verdict file;
- the report step not posting a skipped red night.

The earlier ones:

- a red skipped night posting nothing;
- a green one posting;
- a push or a cancelled run counting as a weekly;
- never overdue;
- the check never run;
- the weekly check run first and unguarded;
- a weekly failure swallowed;
- a #298 failure swallowed;
- an overdue key changing nightly;
- the dedupe reading the first comment.

## ARC-83 note: stability-windows split; client_far_field gets nightly jobs of its own on Linux and Windows (2026-12-07, #746)

**Date** 2026-12-07 · **Status** accepted. Coordinator ruling of 2026-12-06 on #746 · **Design** `.github/workflows/nightly.yml`, `scripts/ci_layer.py` (`stability-replay`, `stability-slow`, `farfield-3d`), `scripts/ci_godot.py` (`OWN_JOB_SYSTEMS`)

Nightly 47687140210 (4246a6df) cancelled three jobs at their timeouts. The stage durations come from their logs.

**stability-windows (90 min).**

- Tonight on Windows: build 10.8 min, restarts 0.9, replay with CA-13 39.5, then `pytest cognition/lm-controller -m slow` cancelled after 38 min.
- The slow cases take 24.3 min on Linux and 30.8 on macOS.
- **Now:** Windows runs the two halves as separate jobs.
  - `stability-windows` runs layer `stability-replay`: build, restarts, replay; about 52 min.
  - `stability-windows-slow` runs layer `stability-slow`: the slow cases, which need no binary; about 45 min expected.
  - Both keep a 90 min cap. Linux and macOS keep the whole `stability` layer, now built from the same two lists.

**clients-windows (100 min) and clients-linux-2 (75 min).**

- Both were cancelled inside `client_far_field`, after 70 and 48 min of that target. The cause is its other tests, not the two sector checks, which were already dedicated.
- Since #657 those tests finish instead of hanging; they take 67 to 100 min in the per-PR `farfield` job.
- **Now:** the nightly clients jobs on Linux and Windows leave the target out, sharded or not, as an impact run does (`OWN_JOB_SYSTEMS`).
  - **Linux:** a new `farfield-linux` job runs it with layer `farfield`, 150 min, as ci.yml does per pull request.
  - **Windows:** `farfield-windows` runs the whole target (layer `farfield-3d`), now 150 min.
  - **macOS:** keeps the target in clients-mac (69 min in all that night), with its two sector checks skipped by name as before.
- **Coverage.** The by-name coverage check is unchanged: the two sector checks stay skipped by name and dedicated on Windows.

**Tests.** `ci_godot.py --self-test` covers:

- the target left out on Linux and Windows, unsharded and sharded;
- the Linux shards still holding every other target exactly once;
- macOS keeping every target;
- each leaving OS having a nightly job of its own.

`ci_nightly.py --self-test` covers the report needing exactly `JOBS`, which now includes `farfield-linux` and `stability-windows-slow`.

**Measured on #763's head** (dispatch 47929666347, groups stability and clients, 2026-12-07; review R1). Job times, start to end:

| Job | Time | Cap before | Cap now |
| --- | --- | --- | --- |
| stability-windows (`stability-replay`) | 41.1 min, success | 90 | 90 |
| stability-windows-slow (`stability-slow`) | 39.8 min, success | 90 | 55 |
| farfield-linux (`farfield`) | 68.5 min, success | 150 | 150 (67 to 100 min per pull request) |
| farfield-windows (`farfield-3d`) | 121.7 min (target 6708 s), one test red | 150 | 160 |
| stability-linux / stability-mac | 51.0 / 64.8 min, success | | |
| clients-linux / clients-linux-2 / clients-windows / clients-mac | 48.5 / 31.2 / 63.9 / 79.0 min | | |

- Every job finished inside its cap. The reds were tests, not timeouts:
  - **farfield-windows:** `the_plain_shot_set_is_the_same_for_a_setting_and_its_source_world` (client_far_field.rs:578) failed. Before this change no Windows job ran it: clients-windows was cancelled inside the target, and farfield-windows ran only the sector checks. So this red is newly visible, not new. It needs an owner before the first nightly after merge.
  - **clients-linux and clients-mac:** the plain Lakeside `--sit-points` probe failed with 2 SEAT CHECKS FAILED. #765's seat shards (run 47927895223, `--slice-seat-clips=groups`, on main plus #765) passed Lakeside at 60 and at 240.
  - **clients-mac** also failed `ci_godot.py tests`.
  - **speech-linux** failed `speech_both_ways` (#748).
- `test_the_far_field_jobs_run_client_far_field` (test_ci_execution.py) checks that each far-field job's layer runs `--test client_far_field --ignored`, and that Windows runs the whole target (review R2).

## ARC-83 note: a test killed at its limit is INCONCLUSIVE, by name (2026-12-08, #777)

**Date** 2026-12-08 · **Status** accepted. Coordinator ruling of 2026-12-08 on #777 (option 3) · **Design** `scripts/ci_layer.py` (`inconclusive_in`, `inconclusive at:`), `scripts/ci_nightly.py` (`judge_job`), `tools/cli/tests/client_far_field.rs`

farfield-windows killed `the_plain_shot_set_is_the_same_for_a_setting_and_its_source_world` at its 60 min `SLICE_LIMIT` on WARP, and the night read that as a FAIL. Nothing was compared; Linux runs the comparison.

- **The test.** A run killed at its limit now panics with `INCONCLUSIVE: the shots did not finish in <limit>; reached: <stages>`.
  - The stages are the scene becoming visible, the far-field warm-up and each shot, each with the second it arrived (`godot_timed`, `stages`).
  - The sibling checks already began their limit messages with `INCONCLUSIVE:`.
- **The layer.** A `cargo test` command counts as inconclusive only when its output shows all of:
  - at least one panic;
  - every panic message beginning `INCONCLUSIVE:`;
  - libtest's `test result: FAILED. … M failed` counts equal to the number of panics.
  - Such a command is recorded `inconclusive at: <command> (exit N): <test>: <first message line>` instead of `failed at:`.
  - Any other failure in that command keeps `failed at:`. The layer and the job still fail, so no per-PR gate reads it as green.
- **The night.** `judge_job` reads `inconclusive at:` as INCONCLUSIVE, with that line as the detail, so #298's table names the test and how far it got.
  - Beside a real failure, the job is FAIL and carries both lines.
  - It is never PASS.
- **Tests.**
  - `test_ci_execution.py`: libtest's own lines as farfield-windows printed them (job 147014777372); `stream()` keeping them; `run()` recording either line.
  - `ci_nightly.py --self-test`: three judge cases.
  - Five mutants, all caught.

## ARC-83 note: memory-scale-12 gets 240 minutes on Windows and 180 on Linux (2026-12-08)

**Date** 2026-12-08 · **Status** accepted. Coordinator rulings of 2026-12-08 · **Design** `.github/workflows/nightly.yml` (`memory-scale-12-windows`, `memory-scale-12-linux`)

The 12-person gate on Windows has outgrown the 120 minutes of the note of 2026-11-30, and Linux is close to it. Job times, start to end:

| Night | Run | Windows | Linux | macOS |
| --- | --- | --- | --- | --- |
| 12-02 | 46837570854 | 98.7 min (about 89 of them the test), failure | 63.0, failure | 87.7, failure |
| 12-06 | 47687140210 | 108.3, failure | 63.7, failure | 64.3, failure |
| 12-07 (dispatch) | 47927508779 | cancelled at 120: an uncached 11.3 min build, then the test still running after 107 min | 61.8 | 71.9 |
| 12-07 | 47948251700 | 93.2 | 102.7 | 65.2 |
| 12-08 | 48170943626 | 72.5 | 100.7 | 75.3 |

- **Windows now has 240** (about 2.2x the slowest finished night). A cancelled night proves nothing about the gate; a longer cap costs only when the job actually runs long.
- On 12-02 and 12-06 every OS's job ended in failure (12-06: the S-7 steady state, #736). A failing gate may stop before its end, so those times are lower bounds; the later rows succeeded.
- **Linux now has 180.** It took 102.7 min on 12-07 (47948251700) and 100.7 on 12-08 (48170943626), only a 1.17x margin under 120. 180 is about 1.75x the slowest.
- **The Linux jump is open as #779.** From about 63 min to about 101 min between 7d9236e6 and c6324fcd. The higher cap must not hide a regression, and #779 holds the cause until it is found.
- **macOS keeps 120.** Its worst was 87.7 min on 12-02 (46837570854), about 1.37x margin.

## ARC-83 note: every ignored test has a job or a stated reason; the nightly runs the long acceptance tests (2026-12-24)

**Date** 2026-12-24 · **Status** proposed with its pull request (#913) · **Design** `scripts/ci_ignored.py`, `scripts/ci_layer.py` (`ACCEPTANCE`), `scripts/ci_godot.py` (`GODOT_NIGHTLY`), `.github/workflows/nightly.yml` (`acceptance-linux`)

#852 broke all six `client_advance` tests unseen, because no job ran them. Many more of the 208 `#[ignore]`d Rust tests on `fb1660030` ran in no job.

- **The rule.** Every ignored test is run by a layer that a workflow runs, or is in `NOT_RUN` with its reason. `ci_godot.py --self-test`, in `fast`, fails otherwise, and also on an entry that a job runs or that names no test, and on an `#[ignore]` whose own `fn` cannot be read, as inside a macro. The crate counts as well as the file name. It proves where a test runs, not that it passes; it does not see an `#[ignore]` that a macro builds, nor that a test behind `#[cfg(windows)]` is absent on a Linux job.
- **Eleven Godot files, 36 tests,** run in the nightly's Linux `clients` shards (three since run 51718816424). Not per pull request, where jobs are the bottleneck; not on macOS, whose `clients` job has no minutes left; and not yet on Windows, whose two `clients` jobs (ARC-110, 2026-12-24) should have about 30 minutes free each by projection, but the split has not been timed.
- **Sixteen acceptance tests** run in the nightly's job `acceptance-linux`, by name, on the release build, on Linux only. A first run of twenty took 26 minutes, so one job holds them (scratch run 51620265279). The sixteenth is the test of #863, which passes again. The other five failed on `fb1660030` (#920). Not in `weekly.yml`: a release needs a green weekly run, and these tests have never been a release gate.
- **Known failures** (`KNOWN_FAILING`: those five and #730) are run by the same job and not counted while they fail as their issue says, because a nightly that is always red hides the next failure. Each entry holds a few words of its expected message. A crash, a time-out or another message fails the step, and so does a test that passes: it belongs in `ACCEPTANCE`. The night's report names the issues every night.
- **A failure that stays red** (`KNOWN_RED_TESTS` in `ci_nightly.py`, 2026-12-26). A test of the ordinary client jobs that fails on main keeps its job red. The report adds its issue behind the test's name and lists it under "Known reds", so the other failures of that job are still seen.
- **A changed file of either list** does not make a pull request's run full. A full run does not have these tests either, so it would cost every job and prove nothing about them. The plan names the file instead (`ci_impact.py`, `late`).
- **The committed saves of `client_3d_undrawn`** are also opened by an ordinary test, without Godot, so a change that refuses them fails in its own pull request.
- **Three tests are deleted.** Each compared today's run with a binary or a save from before changes that were made on purpose, so none could pass again: `needs_controllers` AC-Nc-1, `needs_town` AC-S35-2 (b), `market_settlement` AC-a-9. That a world without needs keeps every other pack's facts stays tested by `systems/consumption/tests/needs_removable.rs`.

## ARC-83 note: the weekly 100-person gate runs in parts (2026-12-29, `ARC-430`)

**Status** accepted with its pull request · **Changes** the note of 2026-11-30 (one job per system, 360 minutes each)

- `weekly.yml` holds one job per system that runs the world, and one for each part of the people: three on Linux, two on Windows, one on macOS. Each has 360 minutes. Which there are follows from `scripts/memory_gate.py`.
- The report has a row for each job and one for the parts together. A part that did not run, or whose record is missing, makes the week red.
- When no weekly run has finished in eight days, the nightly's alarm now names a run that was cut off, says nothing for up to two days while one is still going, and otherwise asks, as before, why the schedule did not start.
