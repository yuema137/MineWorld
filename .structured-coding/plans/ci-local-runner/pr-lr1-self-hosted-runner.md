# PR LR1 — CI on this Mac: a self-hosted GitHub Actions runner

**Lifecycle:** DRAFT, for red-team review and operator freeze. **Not frozen.** Nothing in §§4-7 may be
registered, installed or changed in a workflow until the operator freezes this design.
**Requirement (operator, 2026-12-09):** "ci用本地的 别用github的" ("use local CI, not GitHub's"). The
coordinator chose the option: this Mac becomes a GitHub self-hosted runner. Workflows and required checks
stay. macOS jobs run natively; Linux jobs run in Docker. Windows cannot run here, so it runs GitHub-hosted
only at milestone and nightly.
**Effort:** `ci-local-runner`, one PR (LR1). This file is the step design and the PR design at once.
**Author:** CI lane, 2026-12-09, worktree `/Users/yuema137/mineworld-worktrees/design-ci-local-runner`.
**Audit base:** `origin/main @ e40c664a`. Machine facts measured 2026-12-09:
- Apple silicon `arm64`, macOS 26.2, 10 cores, 24 GiB RAM, 71 GB free on `/System/Volumes/Data`.
- Docker Desktop 29.7.2 daemon up: an `aarch64` VM with 10 CPUs and 7.7 GiB.
- The repository is PUBLIC.
- Required status checks on `main` (branch protection): `fast`, `test`, `test-macos`, `removability`,
  `test-windows`.
- Fork PR approval policy: `first_time_contributors`.

**Ids:** Q-LR-n (operator questions), I-LR-n (invariants), A-LR-n (acceptance), R-LR-n (risks), C-n (commits).

---

## 0. Decisions for the operator (recommendations first)

| Q | Question | Recommendation |
| --- | --- | --- |
| Q-LR-1 | How many CI jobs may run here at once, beside up to 10 agents? | **2**: one macOS runner, one Linux runner. Each holds one `with-slot.sh` slot for the job's whole length (§3). Choose **1** if the agents' heavy jobs must never wait on CI. |
| Q-LR-2 | Runner OS user | **A dedicated macOS user `mwci`** (no admin; home under `/Users/mwci`, runner files in `/Users/yuema137/mineworld-worktrees/ci-runner/`, readable by `mwci`). It cannot read `~/.config/mineworld/secrets.env`, `~/.ssh` or the keychain of `yuema137`. Creating the user needs `sudo`: one operator action. The fallback is running as `yuema137` with a scrubbed environment, which is weaker. |
| Q-LR-3 | Fork PRs | **Never on this machine.** Their jobs route to GitHub-hosted runners (§2, I-LR-1), so their required checks still report. The repo setting becomes "require approval for all outside collaborators". |
| Q-LR-4 | Godot jobs on Linux (`impact-godot`, `farfield`, seat3d) | **Phase 2.** They need an arm64 Godot pin and lavapipe on arm64, which are not proven yet. Until a measured run passes, they stay GitHub-hosted. |
| Q-LR-5 | A PR whose run is `full` because it touches CI or a build root | **Linux and macOS full, Windows not.** Windows runs only for `milestone` and nightly, per the ruling. Today such a PR also ran Windows. |
| Q-LR-6 | `nightly.yml` and `weekly.yml` | **Stay GitHub-hosted.** They run 3+ h jobs and include Windows; moving them would hold the Mac for hours every night. Revisit after LR1 has run a week. |
| Q-LR-7 | The repo setting change in Q-LR-3 and a repository variable `CI_RUNNER` | **Approve both.** They are one `gh api` call each (§6). The variable is the rollback switch (§8). |

## 1. Scope

**In scope:**
- `ci.yml`'s `runs-on` for every job except Windows ones and the Phase-2 Godot jobs.
- The Windows jobs' `if:`, so they run only for `milestone`, dispatch and scratch.
- The `test-windows` gate's text for "Windows deferred".
- A runner kit under `scripts/ci_runner/`: install, register, the two job hooks and the Linux runner image's Dockerfile.
- A decision record `docs/decisions/ARC-<next>.md`, and a note in ARC-154.

**Out of scope:**
- `ci_impact.py` selection rules (I-LR-4).
- Job names, the required checks and the ruleset (I-LR-3).
- The test content, nightly and weekly (Q-LR-6), and release and publish.

## 2. Security (hard requirement)

- **I-LR-1, no fork code here.** Every job that can land on a self-hosted label computes `runs-on` from one
  expression (a reusable snippet in each job). It picks self-hosted only when the event is not a pull request,
  or `github.event.pull_request.head.repo.full_name == github.repository`; otherwise it picks the GitHub-hosted
  label. Pattern:

  ```yaml
  runs-on: ${{ (vars.CI_RUNNER == 'local' && (github.event_name != 'pull_request' || github.event.pull_request.head.repo.full_name == github.repository)) && fromJSON('["self-hosted","mineworld","linux-docker"]') || 'ubuntu-24.04' }}
  ```

  - No workflow uses `pull_request_target`; LR1 adds a test that fails if one does.
  - `test_ci_execution.py` checks that every `runs-on` naming `self-hosted` carries the full fork guard. A
    mutant that drops the guard must fail.
- **I-LR-2, approval for outside contributors.** `gh api -X PUT repos/yuema137/MineWorld/actions/permissions/fork-pr-contributor-approval -f approval_policy=all_external_contributors`.
  This is belt and braces: I-LR-1 already keeps fork jobs off the runner.
- **Secrets.** The runner holds no repository or operator secret. `ci.yml` uses no `secrets.*` today, and each
  job keeps its own short-lived `GITHUB_TOKEN`. The runner's registration token is fetched with `gh api` and piped
  to `config.sh`; it is never written to disk or printed. The runner user (Q-LR-2) cannot read the operator's
  secrets file.
- **Isolation.**
  - Runner state lives in `/Users/yuema137/mineworld-worktrees/ci-runner/{mac,linux}/`, and work in `…/_work`.
  - The Linux runner is a container with the Docker socket. That is root in Docker Desktop's VM, not on the Mac
    host. Only same-repo code reaches it (I-LR-1).
  - Runners are persistent, not ephemeral (ephemeral needs a stored admin token to re-register). The
    job-started hook wipes the previous job's checkout instead (§3).

## 3. Load and disk

- **Slots.** Two runner hooks (`ACTIONS_RUNNER_HOOK_JOB_STARTED` / `_COMPLETED`, `scripts/ci_runner/hooks/`) use
  the same lock directory as `/Users/yuema137/mineworld-worktrees/cast-slots/with-slot.sh`.
  - **Job started:**
    1. Wait while `cast-slots/PAUSE` or `PRIORITY_ONLY` exists, logging why every 60 s.
    2. Acquire `slot-1` or `slot-2` (general slots), recording the runner listener's PID in it. A dead PID
       frees the slot, as `with-slot.sh` does.
    3. Hold the slot for the job's length.
  - **Job completed:** release the slot.
  - **Light jobs skip the slot:** `changes` and the gates `test`, `test-macos`, `test-windows` and
    `removability`. They take seconds and must not queue behind heavy jobs. The list is `LIGHT_JOBS` in the hook,
    pinned by a test.
  - With Q-LR-1 = 2, CI uses both general slots at most. Agents with `CAST_PRIORITY=1` keep slots 3-4.
- **Disk floor 50 GB.**
  - Job started: if free space is under 55 GB, it runs, in order:
    1. `docker image prune -f --filter until=48h`;
    2. `docker builder prune -f --keep-storage 20g`;
    3. removal of `_work/*/*/target` older than 2 days.
  - If space is still under 50 GB, the job fails at once with the reason; it never fills the disk.
  - Job completed: removes the checkout's `target/` only on the macOS runner. The Linux runner keeps its Cargo
    target in a named Docker volume capped by the prune above.
- **Docker VM.** 7.7 GiB is tight for a release build of the workspace in the toolchain container. R-LR-2: if a
  build OOMs, raise Docker Desktop's memory to 12 GiB (an operator setting), never parallel link jobs.
- **Capacity estimate, measured job-minutes on GitHub-hosted runners:**

  | Run | Linux | macOS | Windows |
  | --- | --- | --- | --- |
  | Impact (#788, 48317911856) | 346 | 96 | 118 |
  | Full (48208535669) | 546 | 228 | 388 |

  - At 2 concurrent jobs, assuming the M-series is about twice a hosted runner per job, an impact run takes
    about 1.8 h and a full run about 3.3 h of wall time.
  - That is slower end to end than hosted runners, which run about 20 jobs at once. The ruling chooses local
    anyway; R-LR-1 records the throughput cost. A ready queue of 10 PRs waits. Impact selection and the
    `no duplicate validation` rule matter more than before.

## 4. Job mapping

| Job(s) | Today | After LR1 |
| --- | --- | --- |
| `changes`, `fast`, `test-archive`, `test-shard`, `impact-core`, `impact-python`, `impact-python-probe`, `python` (ubuntu legs), `removability-shard`, `removability`, `scenario`, `ac8`, gates `test`, `test-windows`, `test-macos` | ubuntu-24.04 | `[self-hosted, mineworld, linux-docker]`, fork-guarded |
| `linux-arm` | ubuntu-24.04-arm | the same Linux runner (it is arm64) |
| `test-macos-archive`, `test-macos-shard`, `impact-core-native` (mac leg), `impact-python-macos`, `python` (macos legs), `platforms` (macos leg), `mac` | macos-26 | `[self-hosted, mineworld, macOS]`, fork-guarded |
| `test-windows-archive`, `test-windows-shard`, `impact-python-windows`, `impact-core-native` / `python` / `platforms` Windows legs, `windows` | windows-2025, every selected run | windows-2025 (GitHub-hosted) **only** for the `milestone` label, a milestone dispatch or a scratch branch (Q-LR-5) |
| `impact-godot`, `farfield`, seat3d jobs | ubuntu-24.04 | unchanged in Phase 1 (Q-LR-4) |

- **I-LR-3, required checks keep their names.**
  - `test-windows` still runs on every PR and passes when Windows was not run. Its summary says "Windows
    deferred to milestone/nightly (operator ruling 2026-12-09)", the same pattern as a gate whose work was not
    selected.
  - On a milestone run it judges the Windows jobs as today.
- **I-LR-4, selection unchanged.** `scripts/ci_impact.py` and `ci_changes.py`'s rules are not edited. Only the
  Windows jobs' `if:` gains `&& (milestone)`, where milestone is a new `changes` output `milestone=true|false`
  read from the label or the dispatch input, which `ci_changes.py` already parses.
- **Architecture note.** Linux per-PR becomes arm64; x86_64 Linux is then checked by nightly (GitHub-hosted)
  and milestone runs. The toolchain image's bases (`rust:…-slim-trixie`, `debian:trixie-slim`) are multi-arch,
  so the image builds natively.

## 5. The Linux runner

- `scripts/ci_runner/linux.Dockerfile`: `debian:trixie-slim` (pinned digest), `git`, `python3`, `docker-ce-cli`
  and the `actions-runner-linux-arm64` tarball.
- Run with `docker run -d --restart unless-stopped`, the Docker socket mounted, labels
  `self-hosted,mineworld,linux-docker`, and work under a bind mount of `ci-runner/linux/_work`.
- Jobs then see an ordinary Linux host. The `layer` action's `docker run` of the toolchain image works through
  the socket, as on hosted runners.
- Bind-mount paths must be identical inside and outside, because `docker run -v $PWD` resolves on the daemon.
  The work directory is therefore mounted at the same absolute path. R-LR-3 records this.

## 6. Runner lifecycle

1. **Download** with `gh release download -R actions/runner --pattern 'actions-runner-osx-arm64-*.tar.gz'` (and
   `linux-arm64` for the image) into `ci-runner/dist/`. Verify each file's SHA-256 against the release body.
   No curl.
2. **Register** with `gh api -X POST repos/yuema137/MineWorld/actions/runners/registration-token --jq .token |
   ./config.sh --unattended --url https://github.com/yuema137/MineWorld --token "$(cat)" --name mw-mac-1
   --labels self-hosted,mineworld,macOS --work _work --replace`. The token lives in a pipe and is never stored.
   The Linux container registers the same way at first start, with a token passed by environment for that one
   start, then removed.
3. **Service.**
   - macOS: `./svc.sh install` as `mwci`, a LaunchAgent with `KeepAlive`, so it restarts on crash and at login.
     The Mac must stay logged in to `mwci` (fast user switching), or the service is a LaunchDaemon (needs
     `sudo`; operator's choice at install).
   - Linux: Docker's `--restart unless-stopped`; Docker Desktop starts at login.
4. **Restart behaviour.**
   - A job running when the Mac sleeps, reboots or the service restarts fails ("lost communication"). That is
     reported, never green; it is rerun.
   - The runner self-updates. If GitHub retires the runner version, the service restarts on the new one.
5. **Settings.** The two `gh api` calls of Q-LR-7: the approval policy (I-LR-2), and `gh variable set
   CI_RUNNER --body local`.

## 7. Commits (after freeze)

- **C-1:** the runner kit (`scripts/ci_runner/`: install, register, hooks, Dockerfile, README) with self-tests:
  - the hooks' slot logic against a temp lock dir, PAUSE included;
  - `LIGHT_JOBS`;
  - the disk-floor decision.
- **C-2:** `ci.yml` `runs-on` expressions and the Windows `if:`s; the `milestone` output; the `test-windows`
  deferred text. `test_ci_execution.py` covers:
  - every self-hosted `runs-on` carrying the fork guard (with a mutant);
  - no `pull_request_target`;
  - the Windows jobs gated on milestone;
  - the gate's deferred case executed.
- **C-3:** ARC record and ARC-154 note.
- **Operator steps after merge:**
  1. Create the `mwci` user.
  2. Install and register both runners (C-1's script).
  3. Set `CI_RUNNER=local`.
  4. Set the approval policy.

## 8. Rollback

- Set the repository variable to anything else (`gh variable set CI_RUNNER --body hosted`). Every job returns to
  its GitHub-hosted label on the next run, with no PR.
- Restoring Windows on every PR reverts C-2's `if:` (one small PR).
- Removing the runners: `./svc.sh uninstall`, `config.sh remove` with a removal token from `gh api`, and
  `docker rm -f` of the Linux runner.

## 9. Acceptance

- **A-LR-1:** a same-repo PR runs `fast`, `test`, `test-macos`, `removability` and `test-windows` to completion on
  the self-hosted runners, as shown by each job's runner name.
- **A-LR-2:** a fork PR (a test fork) runs nothing on this machine. Its jobs show GitHub-hosted runner names, or
  wait for approval.
- **A-LR-3:** two PRs at once never put more than two CI jobs in `cast-slots/slot-*`, and `PAUSE` holds new jobs.
- **A-LR-4:** after a full run, free disk is at least 50 GB, and the hook's prune ran when it was needed.
- **A-LR-5:** `CI_RUNNER=hosted` sends the next run to GitHub-hosted.
- **A-LR-6:** a `milestone` run runs the Windows jobs (hosted) and `test-windows` judges them.

## 10. Risks

- **R-LR-1, throughput** (§3). Mitigation: impact selection, batched pushes, Q-LR-1.
- **R-LR-2, the Docker VM's memory** (7.7 GiB) for release builds. Mitigation: raise it to 12 GiB, or keep
  `cargo build --release` jobs (`ac8`, the AC-8 legs) hosted until measured.
- **R-LR-3, Docker-in-Docker paths.** The work directory is mounted at an identical path. The `layer` action is
  checked on the Linux runner before C-2 merges.
- **R-LR-4, arm64-only per-PR Linux** (§4). Mitigation: nightly x86_64.
- **R-LR-5, the Mac asleep or rebooting** fails in-flight jobs. Mitigation: `caffeinate` in the LaunchAgent
  while a job runs (the hook starts and stops it), and reruns.
- **R-LR-6, persistent runner state.** Mitigation: the job-started wipe and same-repo-only code (I-LR-1).
