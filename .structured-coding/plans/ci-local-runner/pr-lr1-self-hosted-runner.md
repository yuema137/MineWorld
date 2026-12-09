# PR LR1 — CI on this Mac: a self-hosted GitHub Actions runner

**Lifecycle:** DRAFT revision 2, for red-team re-review and operator freeze. **Not frozen.** Nothing may be
installed, registered, or changed in a workflow or a repository setting until the operator freezes this design.
Revision 1 (`eab52559`) failed red-team review (`_reviews/804-20261209.md`, R1-R8, N1-N4); §11 traces each finding.
**Requirement (operator, 2026-12-09):** "ci用本地的 别用github的" ("use local CI, not GitHub's"). The coordinator
chose the option: this Mac becomes a GitHub self-hosted runner.
**Effort:** `ci-local-runner`, one PR (LR1). This file is the step design and the PR design at once.
**Author:** CI lane, 2026-12-09, worktree `/Users/yuema137/mineworld-worktrees/design-ci-local-runner`.
**Audit base:** `origin/main @ e40c664a`. Machine facts measured 2026-12-09:
- Apple silicon `arm64`, macOS 26.2, 10 cores, 24 GiB RAM, 71 GB free disk.
- Memory is already under pressure from the agents: swap used 8.2 of 9.2 GiB, about 64 MiB of free pages.
- Docker Desktop 29.7.2: an aarch64 VM, 7.7 GiB, sharing `/Users` as `yuema137`.
- `limactl` is installed (Homebrew); colima and tart are not.
- The repository is PUBLIC.
- Required checks on `main`: `fast`, `test`, `test-macos`, `removability`, `test-windows`.
- Fork-PR approval policy today: `first_time_contributors`.
- `/Users/yuema137` is `drwxr-x---+`, group `staff`.

**Ids:** Q-LR-n (operator questions), I-LR-n (invariants), A-LR-n (acceptance), R-LR-n (risks), C-n (commits).

---

## 0. The plain answer, and the decisions for the operator

**A fully local runner is not sound on this machine as it stands, so it is not proposed.**
- **Isolation (R2).** A Linux runner on Docker Desktop can mount and read the operator's credentials. Docker
  Desktop shares `/Users` as `yuema137`, so any job's `docker run -v /Users/yuema137:/h` reads
  `secrets.env`, the ssh keys, the gh token and the agents' auth files.
- **Memory (R8).** The machine is already deep in swap before any CI job runs.

What can be made sound is a split. Two options follow; the operator chooses (Q-LR-1).

| Option | macOS jobs | Linux jobs | Windows jobs | Light jobs (`changes`, gates) |
| --- | --- | --- | --- | --- |
| **S (recommended): split** | here, native runner as `mwci` | GitHub-hosted | GitHub-hosted | GitHub-hosted |
| **L: split plus local Linux** | here | here, in a dedicated lima VM run by `mwci`, nothing shared from the operator's home | GitHub-hosted | GitHub-hosted |

Option L is offered only behind a measured pilot that shows the memory fits (A-LR-7). Option S needs no VM
and no Docker.

| Q | Question | Recommendation |
| --- | --- | --- |
| Q-LR-1 | Option S or L | **S** now; L only after A-LR-7 passes on S's pilot plus a lima trial. |
| Q-LR-2 | Windows per PR (R7) | **(a) keep GitHub-hosted Windows whenever impact selection reaches it**, as today; it can't run here anyway. Alternative (b) is in §5. Never a green `test-windows` that ran nothing. |
| Q-LR-3 | Repo settings: approval policy `all_external_contributors` (a precondition, I-LR-2) and the variable `CI_RUNNER` | Approve both. |
| Q-LR-4 | The `mwci` user, created with its own primary group (not `staff`); runner root `/Users/mwci/ci-runner` | Approve. It needs `sudo` once, an operator step (§2). `mineworld-worktrees/ci-runner` becomes a symlink for the operator's convenience; `mwci` needs no access into `/Users/yuema137`. |
| Q-LR-5 | Concurrency of local CI jobs | **1** while swap stays above 4 GiB used; **2** only after A-LR-7. |
| Q-LR-6 | `nightly.yml` and `weekly.yml` | Stay hosted. |

## 1. Scope

**In scope (Option S):**
- `runs-on` of the macOS jobs: `test-macos-archive`, `test-macos-shard`, `impact-core-native` (mac leg),
  `impact-python-macos`, `python` (macos legs), `platforms` (macos leg), `mac`.
- `runner.arch` in every cache key that the moved jobs share with hosted jobs.
- The runner kit `scripts/ci_runner/`: install, preflight, the job hooks, the slot holder.
- An ARC record and an ARC-154 note.

**Out of scope:**
- Linux and Windows jobs and their runners, unless Option L is chosen.
- `ci_impact.py` and `ci_changes.py` selection.
- Job names and required checks.
- Test content, nightly and weekly.

## 2. Security (hard requirement)

**I-LR-1, refused by the runner itself.** A PR's `ci.yml` is a fork author's to edit, so the workflow's own guard
is not a control. The job-started hook is the control.
- **Where it lives.** It is installed at `/usr/local/libexec/mineworld-ci/job-started`, owned by root, mode 755.
  The runner's `.env` that names it is `/Users/mwci/ci-runner/mac/.env`, owned by root, mode 644. `mwci` can run
  both but write neither.
- **What it checks, before any step runs.** It reads `$GITHUB_EVENT_NAME`, `$GITHUB_REPOSITORY` and
  `$GITHUB_EVENT_PATH` (the event JSON). It fails the job unless:
  - the event is `push` or `workflow_dispatch`; or
  - the event is `pull_request` and `pull_request.head.repo.full_name == $GITHUB_REPOSITORY`.
  A failed hook fails the job before checkout.
- **Defence in depth, not the control.** The workflow still routes forks to hosted (the `runs-on` expression with
  the same condition), so an honest fork PR still reports its checks.
- **Residual risk, stated.** Same-repo code runs here: operator and agent branches. Such a job, running as
  `mwci`, could start a rogue listener with the runner's credentials (`.credentials` is readable by `mwci`) that
  has no hook. That needs code already trusted to push to this repository. Mitigations:
  - the listener runs under a root-owned LaunchDaemon;
  - the job-completed hook kills any `mwci` process not descended from the daemon;
  - A-LR-2b checks for that.

**I-LR-2, approval as a precondition.**
- `approval_policy=all_external_contributors` is set and read back before `CI_RUNNER=local` is set. The install
  script refuses otherwise, and so does preflight on every listener start.
- **For the operator, plainly:** approving a fork PR's workflow run is code execution on GitHub-hosted runners
  only, because the hook refuses it here. Never remove the hook.
- GitHub advises against self-hosted runners on public repositories. The ARC records why the hook plus approval
  is accepted as mitigation for macOS jobs.

**I-LR-3, nothing of the operator's is readable by `mwci`.**
- `mwci` is created with a new primary group `mwci` (`dscl`, `sudo`), so it is not in `staff`. Its home is
  `/Users/mwci`, mode 700.
- `/Users/yuema137` stays `drwxr-x--- staff`, which `mwci` can no longer enter.
- `mwci` holds no secret. `ci.yml` uses no `secrets.*`; each job has its short-lived `GITHUB_TOKEN`.
- **Registration token (N2).** Fetched by the operator's `gh api` and piped to `config.sh` as `mwci` (`sudo -u
  mwci`). It is never stored, exported or placed in a container.
- **Canary (A-LR-2c).** A file `~/.config/mineworld/ci-canary`, mode 600, owned by `yuema137`. A pilot job tries
  to read it by path, through `/Users/yuema137` traversal and through `find /Users`, and must fail all three.
- **Option L only.** The lima VM is created by `mwci` with `mounts: []`, so it shares nothing from the host. The
  workspace is cloned inside the VM, and Docker runs inside the VM. Agents' Docker Desktop use is untouched.

## 3. Load, slots and disk

- **Slots, held by a host process tied to the job (R4).** The job-started hook (as `mwci`):
  1. waits while `cast-slots/PAUSE` or `PRIORITY_ONLY` exists;
  2. starts a detached `slot-holder` that takes `slot-1` or `slot-2` with `mkdir` in
     `/Users/yuema137/mineworld-worktrees/cast-slots/` and writes its own PID;
  3. `slot-holder` polls the PID of `Runner.Worker` (the hook's ancestor, found by walking `ps -o ppid`) every
     10 s, and removes the slot when the Worker is gone.
  `with-slot.sh`'s stale check (`kill -0` on the holder's PID) stays correct because both are host processes.
  Two follow-ons:
  - The hook and the holder need write access to the lock directory only. That directory moves to
    `/Users/Shared/mineworld-slots` (mode 1777, group `mwci` + `staff`), and `with-slot.sh` reads it there. C-1
    changes `with-slot.sh`, by the operator's leave, in a separate commit.
  - The job-completed hook also removes the slot. A killed Worker frees it within 10 s.
- **Light jobs (R5).** `changes` and the gates stay GitHub-hosted, so nothing on the critical path queues here.
- **Disk.**
  - Job started: below 55 GB free it removes `/Users/mwci/ci-runner/mac/_work/*/*/target` older than 2 days; below
    50 GB it fails the job with `disk floor: N GB free`.
  - **Reviews classify such a failure as INCONCLUSIVE, never FAIL** (ARC).
  - Job completed: no wipe of `target/`. A warm target is the point of a local runner. The 55 GB prune bounds it.
- **Memory.** Concurrency 1 (Q-LR-5). The hook also waits while swap used is above 8 GiB (`sysctl
  vm.swapusage`), logging why, so a job never starts into a swapping machine.

## 4. Architecture and the moved jobs (R3)

**Option S moves only macOS jobs**, and those already run on arm64 macOS when hosted (`macos-26`). Godot's macOS
build, uv and rustup behave the same. Each moved job is audited in C-1:

| Job | Steps | Local assumption to cover |
| --- | --- | --- |
| `test-macos-archive` / `-shard` | checkout, `native` layer, the archive artifact | `rustup` and the pinned toolchain, nextest, disk |
| `impact-core-native` (mac) | `native` layer | as above |
| `impact-python-macos`, `python` (macos) | `python-native` action: uv, Python | uv on PATH, Python from uv |
| `platforms` (macos) | `native` layer | as above |
| `mac` | `native` layer `parity`, an artifact | release build memory |

- **Preflight (N3).** `scripts/ci_runner/preflight` checks an explicit inventory before the listener starts:
  - Xcode CLT, git, git-lfs (for `ci_cast_lfs.py`), rustup with the toolchain of `rust-toolchain.toml`,
    cargo-nextest, uv, Python 3.12+;
  - free disk; the approval policy (I-LR-2); the hook's owner and mode (I-LR-1).
  It refuses to start on any miss and names it.
- **Cache keys.** Every `actions/cache` key used by a moved job gains `${{ runner.arch }}` and the runner kind:
  `-local` versus hosted, so a warm local `target/` is never uploaded over a hosted one or the reverse.
- **Option L additionally needs:**
  - an arm64 Godot pin in `ci_godot.py` beside the x86_64 one, selected by architecture, with the arch in the
    Godot cache key;
  - `sudo apt-get` available, which holds in a lima Ubuntu VM;
  - the `layer` action's `$HOME/.mineworld-ci-cargo` and `$RUNNER_TEMP` at real VM paths, which holds because the
    runner runs in the VM, not in a container.
  `fast` stays hosted under Option L until an arm64 `fast` run passes with `gdscript=true`.

## 5. Windows (R7)

- **(a) Recommended: unchanged.** Hosted Windows runs whenever impact selection reaches it, as the ruling of
  2026-12-06 made `test-windows` required. The 2026-12-09 ruling says "use local CI" and does not address
  Windows, which cannot run here.
- **(b) Alternative, only if the operator rules it:** Windows deferred to milestone and nightly.
  - `test-windows`'s check-run title and summary say "Windows NOT RUN, deferred (ruling <date>)".
  - A nightly Windows failure opens a blocking issue.
  - Windows-specific changes (`cfg(windows)`, `*.ps1`, the platform markers of `ci_impact.py`) still select hosted
    Windows on the PR.
- **A PR that changes CI keeps one full run on its final head** (rule of 2026-11-27), LR1 included.

## 6. Runner lifecycle

1. **Download (operator, as `mwci`).** `gh release download -R actions/runner --pattern
   'actions-runner-osx-arm64-*.tar.gz'` into `/Users/mwci/ci-runner/dist/`, SHA-256 checked against the
   release body. No curl.
2. **Register.** `gh api -X POST repos/yuema137/MineWorld/actions/runners/registration-token --jq .token | sudo -u
   mwci ./config.sh --unattended --url https://github.com/yuema137/MineWorld --token "$(cat)" --name mw-mac-1
   --labels self-hosted,mineworld,macOS --work _work --replace`.
3. **Service (N1, decided).** A **LaunchDaemon**: `/Library/LaunchDaemons/com.mineworld.ci-runner.plist`, root
   owned, `UserName mwci`, `KeepAlive`, `RunAtLoad`, preflight as the first step.
   - It runs without a GUI login.
   - The moved jobs need no window server: no Godot rendering among them (the `mac` job is `parity`).
   - Any later job that needs a GUI session stays hosted.
4. **Restart behaviour.**
   - A sleep, reboot or daemon restart fails the running job ("lost communication"). That is reported, never
     green, and the job is rerun.
   - The hook runs `caffeinate -i -w <Worker PID>` so the Mac does not sleep mid-job.
   - The runner self-updates in place.

## 7. Pilot, throughput and the rollback trigger (R6, R8)

**Corrected estimate.** Option S's local work is the macOS job-minutes alone:
- an impact run carries 96 min (#788, 48317911856) and a full run 228 min (48208535669);
- at concurrency 1 and an unmeasured speed factor of 1, that is about **1.6 h** per impact run and **3.8 h** per
  full run of macOS work;
- it is serial with other PRs.

For Option L, Linux alone adds about **2.9 h** (impact) and **4.6 h** (full) at concurrency 2 (red-team figures),
before the agents' CPU share.

**The pilot (acceptance, A-LR-6 and A-LR-7).**
- One impact run and one full run on the real runner, with agents active.
- Record: wall time per job against its hosted time, peak memory pressure, swap used, and free disk before and
  after.

**Rollback trigger.** Roll back if, over a 3-day window, either holds:
- the median wait of a PR's local jobs exceeds 2 h;
- swap used exceeds 8.5 GiB at a job's start on more than a third of jobs.

## 8. Rollback (N4)

1. `gh variable set CI_RUNNER --body hosted`. Every moved job goes back to its hosted label on the next run.
2. **Cancel the queued work.** Jobs already queued for the `self-hosted` label wait (pending, not red) up to 24 h
   for a runner. Cancel those runs (`gh run cancel`) and rerun them.
3. **An offline runner raises an alert.** The listener's health is checked every 30 min by a LaunchAgent of the
   operator's (`gh api …/actions/runners`). If the runner is offline while `CI_RUNNER=local`, it posts one comment
   on #298.
4. **Removal.** Unload the daemon, run `config.sh remove` with a `gh api` removal token, and delete `mwci`.

## 9. Commits (after freeze)

- **C-1:** `scripts/ci_runner/` (preflight, hooks, slot-holder, install script that refuses without I-LR-2, plist
  template) with self-tests:
  - the hook's fork refusal from recorded event JSONs (same-repo PR, fork PR, push, dispatch, an unknown event);
  - the slot holder against a temp lock dir (PAUSE, a killed Worker);
  - the disk and swap gates.
- **C-2:** `with-slot.sh` and its lock directory moved to `/Users/Shared/mineworld-slots`. This is a separate
  commit because every lane uses it.
- **C-3:** `ci.yml`, for the macOS jobs only:
  - `runs-on` from `vars.CI_RUNNER`, with the fork condition;
  - cache keys with `runner.arch` and the runner kind.
  `test_ci_execution.py` pins both, with mutants, and checks that no `pull_request_target` exists.
- **C-4:** ARC record (the public-repo rationale, INCONCLUSIVE for machine-state failures, arm64 notes) and an
  ARC-154 note.
- **Operator steps after merge:**
  1. Create `mwci` (I-LR-3).
  2. Set the approval policy.
  3. Run the install script, which checks I-LR-1 and I-LR-2.
  4. Run the pilot (§7).
  5. Then `CI_RUNNER=local`.

## 10. Acceptance

- **A-LR-1:** a same-repo PR runs `test-macos`'s jobs on `mw-mac-1` (the runner name in each job) to completion.
- **A-LR-2:**
  - (a) A test fork's PR that edits `ci.yml` to put a job on `[self-hosted, mineworld, macOS]` is refused by the
    hook before checkout, as the job log shows.
  - (b) After a same-repo job, no `mwci` process outlives it.
  - (c) The canary file is unreadable to a job by all three routes.
- **A-LR-3:** the slot is held while a local job runs and freed within 10 s when its Worker is killed. `PAUSE`
  holds a new job.
- **A-LR-4:** below the disk floor a job fails with `disk floor`, and is classified INCONCLUSIVE.
- **A-LR-5:** `CI_RUNNER=hosted` sends the next run to hosted runners, and queued runs are cancelled and rerun.
- **A-LR-6:** the pilot's wall times are recorded, per job, against hosted.
- **A-LR-7:** the pilot's peak memory pressure and swap are recorded. Q-LR-5's concurrency 2, and Option L, need
  swap under 6 GiB at peak.

## 11. Red-team findings traced

| Finding | Resolution |
| --- | --- |
| R1 | I-LR-1 is now a root-owned runner hook reading `$GITHUB_EVENT_PATH`. I-LR-2 is a precondition. A-LR-2(a) uses a fork that edits `runs-on`. The ARC records the public-repo rationale. |
| R2 | Docker Desktop is not used for CI. Option S has no Linux runner; Option L uses a lima VM with no host mounts. `mwci` gets its own primary group and no access into `/Users/yuema137`. Canary test A-LR-2(c). The plain statement is in §0. |
| R3 | Option S moves only macOS jobs, already arm64 when hosted. Cache keys gain `runner.arch`. Option L's Godot pin, apt and mount needs are listed in §4. `fast` stays hosted. |
| R4 | A host-side slot holder tied to the Worker PID; killed-Worker acceptance A-LR-3. |
| R5 | Light jobs stay hosted. |
| R6 | Corrected per-OS estimate; pilot; rollback trigger (§7). |
| R7 | (a) recommended, (b) as a question; never a green check that ran nothing; CI PRs keep one full run (§5). |
| R8 | Memory measured now (swap 8.2/9.2 GiB). A swap gate in the hook. A-LR-7. Disk-floor failures are INCONCLUSIVE. `ac8` stays hosted (Linux). |
| N1-N4 | LaunchDaemon decided; no token in containers or the environment; preflight inventory; rollback cancels queued runs and alerts on an offline runner. |

## 12. Risks

- **R-LR-1, throughput.** Serial local macOS work. Mitigation: the pilot and the trigger.
- **R-LR-2, memory.** The machine is already swapping. Mitigation: concurrency 1 and the swap gate.
- **R-LR-3, residual same-repo risk** (§2). Mitigation: the root-owned daemon and the stray-process kill.
- **R-LR-4, moving the lock directory** touches every lane. Mitigation: a separate commit, and `with-slot.sh`
  falls back to the old path for one week.
