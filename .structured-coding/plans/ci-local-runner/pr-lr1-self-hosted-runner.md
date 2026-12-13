# PR LR1 — CI on this Mac: a self-hosted GitHub Actions runner

**`DESIGN FROZEN 2026-12-09 (operator: "定稿，开始做"; §0 answered as recommended)`**

**Lifecycle:** FROZEN at revision 5 (`5d0c82d3`). Red team: r1 to r3 failed and were revised; r4 passed with two
text fixes (C1, C2) and nits, applied in r5. Scope, invariants and acceptance are frozen; progress, evidence and
bounded corrections stay writable.

**Operator rulings at freeze (2026-12-09), answering §0:**
- **Q-LR-1:** approval policy `all_external_contributors`, and the repository variable `CI_RUNNER`.
- **Q-LR-2:** the `mwci` user with its own primary group, and a root-owned LaunchDaemon. One operator `sudo`; the
  coordinator shows the operator the script first.
- **Q-LR-3:** slots, `PAUSE` and `PRIORITY_ONLY` move to `/Users/Shared/mineworld-slots`.
- **Q-LR-4:** concurrency 1, raised to 2 only if the pilot's peak swap stays under 6 GiB (A-LR-7).

**Execution rules (coordinator, at freeze):**
- The implementation runs in a fresh session.
- Every root or `sudo` step goes into **one reviewed install script**, which the operator runs themself
  (`! sudo …`). Agents never run `sudo`.
- The repository-settings changes (approval policy, `CI_RUNNER`) are made with `gh` only after the operator confirms
  in chat.
- Merge requires the operator's authorization, as for every code PR.
Revision 1 (`eab52559`) failed red-team review (`_reviews/804-20261209.md`, R1-R8, N1-N4); §11 traces each finding.
Revision 2 (`79532df8`) offered Option S (macOS local) and Option L (also Linux local, in a VM). **The operator
chose the compromise ("折中吧", 2026-12-09):**
- only the macOS jobs move to this Mac;
- Linux and Windows stay GitHub-hosted. Windows still runs whenever impact selection reaches it, and a PR
  that changes CI keeps one full run;
- no Docker runner at all.
Option L, the VM and every Linux-on-this-Mac item are removed in this revision.
Revision 3 (`e14f4a82`) failed on narrow points: R3-1, R3-2 and two nits. Revision 4 answers them in §2, §3,
§6 and §11. Revision 4 (`c8b4ec60`) passed with two text fixes, C1 and C2, and nits; revision 5 applies them.
**Requirement (operator, 2026-12-09):** "ci用本地的 别用github的" ("use local CI, not GitHub's"). The coordinator
chose the option: this Mac becomes a GitHub self-hosted runner.
**Effort:** `ci-local-runner`, one PR (LR1). This file is the step design and the PR design at once.
**Author:** CI lane, 2026-12-09, worktree `/Users/yuema137/mineworld-worktrees/design-ci-local-runner`.
**Audit base:** `origin/main @ e40c664a`. Machine facts measured 2026-12-09:
- Apple silicon `arm64`, macOS 26.2, 10 cores, 24 GiB RAM, 71 GB free disk.
- Memory is already under pressure from the agents: swap used 8.2 of 9.2 GiB, about 64 MiB of free pages.
- Docker Desktop 29.7.2: an aarch64 VM, 7.7 GiB, sharing `/Users` as `yuema137`.
- The repository is PUBLIC.
- Required checks on `main`: `fast`, `test`, `test-macos`, `removability`, `test-windows`.
- Fork-PR approval policy today: `first_time_contributors`.
- `/Users/yuema137` is `drwxr-x---+`, group `staff`.

**Ids:** Q-LR-n (operator questions), I-LR-n (invariants), A-LR-n (acceptance), R-LR-n (risks), C-n (commits).

---

## 0. Ruling and remaining operator decisions

**Ruled (2026-12-09).** macOS jobs run here on a native runner as `mwci`. Linux, Windows and the light jobs
(`changes`, the gates) stay GitHub-hosted. There is no Docker runner.

**Why nothing more is proposed.** A Linux runner on Docker Desktop could read the operator's credentials:
Docker Desktop shares `/Users` as `yuema137`. The machine is also already swapping before any CI job.

| Q | Question | Recommendation |
| --- | --- | --- |
| Q-LR-1 | Repo settings: approval policy `all_external_contributors` (a precondition, I-LR-2) and the variable `CI_RUNNER` (the switch, §8) | Approve both. |
| Q-LR-2 | The `mwci` user: its own primary group (not `staff`), runner root `/Users/mwci/ci-runner`, a root-owned LaunchDaemon | Approve. It needs `sudo` once, an operator step (§2, §6). `mineworld-worktrees/ci-runner` is a symlink for the operator's convenience; `mwci` needs no access into `/Users/yuema137`. |
| Q-LR-3 | Moving the slot lock directory, `PAUSE` and `PRIORITY_ONLY` to `/Users/Shared/mineworld-slots` (inherited ACL for `yuema137` and `mwci`), behind a drain under `PAUSE` (§3, C-2) | Approve. A one-time cut-over, never two live directories; `with-slot.sh` replaced by rename, never in place. |
| Q-LR-4 | Concurrency of local macOS jobs | **1**. Raise to 2 only if A-LR-7 shows peak swap under 6 GiB. |

## 1. Scope

**In scope:**
- `runs-on` of the macOS jobs: `test-macos-archive`, `test-macos-shard`, `impact-core-native` (mac leg),
  `impact-python-macos`, `python` (macos legs), `platforms` (macos leg), `mac`.
- `runner.arch` in every cache key that the moved jobs share with hosted jobs.
- The runner kit `scripts/ci_runner/`: install, preflight, the job hooks, the slot holder.
- An ARC record and an ARC-154 note.

**Out of scope:**
- Linux and Windows jobs: they stay GitHub-hosted, unchanged.
- `ci_impact.py` and `ci_changes.py` selection.
- Job names and required checks.
- Test content, nightly and weekly.

## 2. Security (hard requirement)

**I-LR-1, refused by the runner itself.** A PR's `ci.yml` is a fork author's to edit, so the workflow's own guard
is not a control. The job-started hook is the control.
- **Where it lives.** It is installed at `/usr/local/libexec/mineworld-ci/job-started` and `job-completed`, owned
  by root, mode 755.
  - The hook paths are set in the root-owned LaunchDaemon plist's `EnvironmentVariables`
    (`ACTIONS_RUNNER_HOOK_JOB_STARTED`, `…_COMPLETED`), not in a file `mwci` can write.
  - The runner directory `/Users/mwci/ci-runner/mac` is root-owned (755). Only these are `mwci`'s:
    - `_work/` and `_diag/` (writable);
    - `.credentials` and `.credentials_rsaparams` (readable, mode 600, owner `mwci`).
    - `.runner` (the runner's name, labels and work directory) is root-owned, mode 644: `mwci` reads it and
      cannot change the labels or the work directory.
  - The runner is configured with `--disableupdate`, so it never rewrites its own binaries. Updates are an operator
    step: download, verify, replace as root.
  - Preflight re-verifies the owner and mode of every one of these at every daemon start, and refuses to start on
    any difference.
- **What it checks, before any step runs.** It reads `$GITHUB_EVENT_NAME`, `$GITHUB_REPOSITORY` and
  `$GITHUB_EVENT_PATH` (the event JSON). It fails the job unless:
  - the event is `push` or `workflow_dispatch`; or
  - the event is `pull_request` and `pull_request.head.repo.full_name == $GITHUB_REPOSITORY`.
  A failed hook fails the job before checkout.
- **It fails closed.** It parses the event with a pinned, root-owned `/usr/local/libexec/mineworld-ci/jq`. Each of
  the following fails the job with the reason:
  - that binary is missing or fails;
  - the event file is unreadable or unparsable;
  - `head.repo` is null or absent (a deleted fork).
- **Defence in depth, not the control.** The workflow still routes forks to hosted (the `runs-on` expression with
  the same condition), so an honest fork PR still reports its checks.
- **Residual risk, stated.** Same-repo code runs here: operator and agent branches. Such a job, running as
  `mwci`, could start a rogue listener with the runner's credentials (`.credentials` is readable by `mwci`) that
  has no hook. That needs code already trusted to push to this repository. Mitigations:
  - the listener runs under a root-owned LaunchDaemon;
  - the job-completed hook kills any `mwci` process not descended from the daemon;
  - A-LR-2b checks for that.
- **`mwci`'s persistence routes, checked by preflight at every daemon start and again by the job-started hook
  before every job.** Both run as `mwci`. Any hit refuses the start or fails the job, naming it:
  - `crontab -l` (as `mwci`) prints nothing;
  - `/Users/mwci/Library/LaunchAgents` is absent or empty;
  - no login items or `~/.zshrc`, `~/.zprofile`, `~/.bash_profile` or `~/.profile` exist in `/Users/mwci`;
  - the toolchains `mwci` executes are root-owned or the operator's, not `mwci`-writable: `/opt/homebrew`,
    `/usr/local/libexec/mineworld-ci`, and rustup and uv as installed for `mwci` under a root-owned
    `/Users/mwci/.toolchains` (read-only to `mwci`).
  A route preflight cannot see remains a residual same-repo risk. The job-started hook removes `_work/*/*`
  except `target/`, so the named residue is **`target/`**. A same-repo job can leave a build script output or a
  binary there that a later job runs (Cargo's build scripts, test binaries). That needs code already trusted to
  push to this repository. A `cargo clean` happens whenever the cache key changes (the toolchain or the lock file),
  and the 55 GB prune ages it out.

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
## 3. Load, slots and disk

- **The lock directory (R3-1).** Slots, `PAUSE` and `PRIORITY_ONLY` all move to `/Users/Shared/mineworld-slots`.
  - Owner root, mode 0770, group `mwslots`, which holds `yuema137` and `mwci`.
  - Inherited ACL entries for **each user by name** as well as the group: `user:yuema137` and `user:mwci`, each
    `allow list,add_file,add_subdirectory,delete_child,readattr,writeattr,readextattr,writeextattr,file_inherit,directory_inherit`.
    Every slot directory and file either user creates is then removable by the other. No sticky 1777.
  - **Running lanes.** A process started before `yuema137` joined `mwslots` lacks the group. The named
    `user:yuema137` entry covers it, so it needs no restart. A-LR-3 tests that from a process started before the
    group change.
  - **Loud failure.** The new `with-slot.sh` checks the directory first. If it cannot list it or create a slot for a
    reason other than "exists" (EACCES, ENOENT), it exits 2 with `with-slot: cannot use
    /Users/Shared/mineworld-slots: <reason>`. It never waits silently or runs the command unslotted.
  - Nothing CI needs stays under `/Users/yuema137`.
- **`with-slot.sh`, corrected for two users (C-2).**
  - **A live holder counts as alive across users.** The stale check is `ps -p "$pid" >/dev/null`, not `kill -0`:
    `kill -0` on another user's live process returns EPERM, which the old script read as dead.
  - **A failed reclaim never spins.** If removing a stale slot fails, the script moves to the next slot. After a
    full pass it sleeps 10 s, as it does when all slots are busy.
  - **Replaced by rename.** The new script is written as `with-slot.sh.new` and moved over the old one with `mv`
    (an atomic rename). A running `sh` keeps reading its open file, so a lane mid-run never reads a half-written
    script.
- **Cut-over, never two live directories.**
  1. The operator creates `cast-slots/PAUSE`. New heavy jobs wait.
  2. **Drain by filling.** The cut-over script (C-2) loops every second over `cast-slots/slot-1` … `slot-4`.
     Whenever one is absent, because its job finished or it was never taken, it creates it at once with no `pid`
     file. It ends when all four exist with no `pid` file.
     - The old script checks `PAUSE` only at start. A lane already past that check loops over the slots.
     - The old script reclaims only a slot whose `pid` names a dead process; a slot with no `pid` is busy to it.
     - So, as each running job ends, its slot is refilled before an old waiter's next 10 s pass, and old waiters
       find every slot busy forever (logging nothing). The script's 1 s loop wins the race against the old
       script's 10 s sleep. A-LR-3 tests a waiter racing it.
  3. Install the new `with-slot.sh` by rename. It reads only `/Users/Shared/mineworld-slots`. The old `cast-slots/`
     keeps its `PAUSE`, its four `pid`-less slots and a `MOVED` note, permanently.
  4. Create `/Users/Shared/mineworld-slots/PAUSE`, restart the lanes found waiting on the old script, then remove
     the new `PAUSE` when ready.
  There is no period in which two directories count slots, so capacity is never doubled.
- **The job's slot, held by a host process tied to the job (R4).** The job-started hook, as `mwci`:
  1. **Fails closed on the controls.** If it cannot read the directory, or cannot tell whether `PAUSE` or
     `PRIORITY_ONLY` exists, it fails the job with the reason.
  2. Waits while `PAUSE` or `PRIORITY_ONLY` exists, logging every 60 s.
  3. Starts a detached `slot-holder` that takes `slot-1` or `slot-2` in `/Users/Shared/mineworld-slots` with
     `mkdir`, and writes its own PID.
  4. `slot-holder` polls the PID of `Runner.Worker` (the hook's ancestor, found by walking `ps -o ppid`) every
     10 s, and removes the slot when the Worker is gone.
  The job-completed hook also removes the slot. A killed Worker frees it within 10 s, and a killed holder is
  reclaimed by any lane through `ps -p`.
- **Light jobs (R5).** `changes` and the gates stay GitHub-hosted, so nothing on the critical path queues here.
- **Disk.**
  - Job started: below 55 GB free it removes `/Users/mwci/ci-runner/mac/_work/*/*/target` older than 2 days; below
    50 GB it fails the job with `disk floor: N GB free`.
  - **Reviews classify such a failure as INCONCLUSIVE, never FAIL** (ARC).
  - Job completed: no wipe of `target/`. A warm target is the point of a local runner. The 55 GB prune bounds it.
- **Memory.** Concurrency 1 (Q-LR-4). The hook also waits while swap used is above 8 GiB (`sysctl
  vm.swapusage`), logging why, so a job never starts into a swapping machine.

## 4. Architecture and the moved jobs (R3)

**Only macOS jobs move**, and those already run on arm64 macOS when hosted (`macos-26`). Godot's macOS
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

## 5. Windows (R7, ruled)

- **Unchanged and GitHub-hosted.** Hosted Windows runs whenever impact selection reaches it (operator
  2026-12-09; `test-windows` required since 2026-12-06). LR1 edits no Windows job.
- `test-windows` is never a green check that ran nothing. Its existing behaviour stands: a gate whose work was
  not selected says why in its summary.
- **A PR that changes CI keeps one full run on its final head** (rule of 2026-11-27), LR1 included.

## 6. Runner lifecycle

1. **Download (operator, as `mwci`).** `gh release download -R actions/runner --pattern
   'actions-runner-osx-arm64-*.tar.gz'` into `/Users/mwci/ci-runner/dist/`, SHA-256 checked against the
   release body. No curl.
2. **Register.** `gh api -X POST repos/yuema137/MineWorld/actions/runners/registration-token --jq .token | sudo -u
   mwci ./config.sh --unattended --url https://github.com/yuema137/MineWorld --token "$(cat)" --name mw-mac-1
   --labels self-hosted,mineworld,macOS --work _work --replace --disableupdate`. Then the install script sets
   §2's ownership: the runner directory root-owned, only `_work`, `_diag` and the credential files `mwci`'s.
3. **Service (N1, decided).** A **LaunchDaemon**: `/Library/LaunchDaemons/com.mineworld.ci-runner.plist`, root
   owned, `UserName mwci`, `KeepAlive`, `RunAtLoad`, preflight as the first step, and the two hook paths in
   `EnvironmentVariables` (§2).
   - It runs without a GUI login.
   - The moved jobs need no window server: no Godot rendering among them (the `mac` job is `parity`).
   - Any later job that needs a GUI session stays hosted.
4. **Restart behaviour.**
   - A sleep, reboot or daemon restart fails the running job ("lost communication"). That is reported, never
     green, and the job is rerun.
   - The hook runs `caffeinate -i -w <Worker PID>` so the Mac does not sleep mid-job.
   - The runner never self-updates (`--disableupdate`). If GitHub retires its version, jobs stop being assigned;
     preflight's version check warns two weeks ahead from the release feed (`gh release view -R actions/runner`).

## 7. Pilot, throughput and the rollback trigger (R6, R8)

**Corrected estimate.** The local work is the macOS job-minutes alone:
- an impact run carries 96 min (#788, 48317911856) and a full run 228 min (48208535669);
- at concurrency 1 and an unmeasured speed factor of 1, that is about **1.6 h** per impact run and **3.8 h** per
  full run of macOS work;
- it is serial with other PRs.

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
  - the slot holder against a temp lock dir (PAUSE, a killed Worker, unreadable controls failing closed);
  - the hook failing closed on a missing `jq`, an unreadable event file, and a null `head.repo`;
  - preflight refusing on a changed owner or mode, and on each persistence route;
  - the disk and swap gates.
- **C-2:** the new `with-slot.sh` (`ps -p` liveness, no-spin reclaim, the new directory) and the cut-over
  script of §3, installed by rename. This is a separate commit because every lane uses it. A self-test runs two
  users' worth of holders in a temp directory: a live holder is never reclaimed, and a failed reclaim sleeps.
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
- **A-LR-3:**
  - the slot is held while a local job runs, and freed within 10 s when its Worker is killed;
  - `PAUSE` holds a new job, and the hook fails the job when the controls are unreadable;
  - a lane waiting on full slots sleeps rather than spins (CPU under 1 % for one minute);
  - a lane reclaims a slot after its holder, `mwci`'s `slot-holder`, is killed;
  - while CI holds a slot, a lane never removes it (the EPERM case);
  - a lane running the **old** script, started before step 1 and past its `PAUSE` check, never takes a slot
    during or after the drain: when a running job frees `slot-N`, the drain refills it first, and the old waiter
    waits on the filled `cast-slots/slot-1..4`;
  - a lane started before `yuema137` joined `mwslots` takes and frees a new slot through the named ACL entry, and
    the new script exits 2 with its message when the directory is made unreadable.
- **A-LR-4:** below the disk floor a job fails with `disk floor`, and is classified INCONCLUSIVE.
- **A-LR-5:** `CI_RUNNER=hosted` sends the next run to hosted runners, and queued runs are cancelled and rerun.
- **A-LR-6:** the pilot's wall times are recorded, per job, against hosted.
- **A-LR-7:** the pilot's peak memory pressure and swap are recorded. Q-LR-4's concurrency 2 needs swap under 6 GiB at
  peak.

## 11. Red-team findings traced

| Finding | Resolution |
| --- | --- |
| R1 | I-LR-1 is now a root-owned runner hook reading `$GITHUB_EVENT_PATH`. I-LR-2 is a precondition. A-LR-2(a) uses a fork that edits `runs-on`. The ARC records the public-repo rationale. |
| R2 | No Docker runner (ruling). `mwci` gets its own primary group and no access into `/Users/yuema137`. Canary test A-LR-2(c). The plain statement is in §0. |
| R3 | Only macOS jobs move, and they are already arm64 when hosted. Cache keys gain `runner.arch` and the runner kind. No Docker runner, so the Godot pin, apt and container-mount items do not arise. `fast` stays hosted. |
| R4 | A host-side slot holder tied to the Worker PID; killed-Worker acceptance A-LR-3. |
| R3-1 (r3) | `ps -p` liveness across users; no-spin reclaim; a shared directory with an inherited ACL, not 1777; `PAUSE` and `PRIORITY_ONLY` moved with the slots, read fail-closed by the hook; one cut-over behind a drain; `with-slot.sh` replaced by rename; A-LR-3 extended. |
| R3-2 (r3) | `--disableupdate`; a root-owned runner directory with only `_work`, `_diag` and the credentials `mwci`'s; hook paths in the root-owned plist; preflight re-verifies at every start. |
| C1, C2, nits (r4) | The old directory is filled with `slot-1..4` lacking `pid` files, so old-script waiters never take a slot. Named ACL entries for `yuema137` and `mwci`. `with-slot.sh` fails loudly on an unusable directory. `.runner` is root-owned. Preflight uses `crontab -l` as `mwci`, and the job-started hook repeats the persistence checks. `target/` is named as the residue. |
| Nits (r3) | The hook fails closed on a missing `jq`, an unreadable event, or a null `head.repo`. `mwci`'s persistence routes are checked by preflight; the rest is listed as residual risk. |
| R5 | Light jobs stay hosted. |
| R6 | Corrected per-OS estimate; pilot; rollback trigger (§7). |
| R7 | (a) recommended, (b) as a question; never a green check that ran nothing; CI PRs keep one full run (§5). |
| R8 | Memory measured now (swap 8.2/9.2 GiB). A swap gate in the hook. A-LR-7. Disk-floor failures are INCONCLUSIVE. `ac8` stays hosted (Linux). |
| N1-N4 | LaunchDaemon decided; no token in containers or the environment; preflight inventory; rollback cancels queued runs and alerts on an offline runner. |

## 12. Risks

- **R-LR-1, throughput.** Serial local macOS work. Mitigation: the pilot and the trigger.
- **R-LR-2, memory.** The machine is already swapping. Mitigation: concurrency 1 and the swap gate.
- **R-LR-3, residual same-repo risk** (§2). Mitigation: the root-owned daemon and the stray-process kill.
- **R-LR-4, moving the lock directory** touches every lane. Mitigation: a separate commit, a drain under `PAUSE`,
  a single cut-over, and replacement by rename.

---

## 13. Execution ledger (live; written by the implementation session)

### 13.1 Execution contract

- **PROJECT / PR:** `ci-local-runner` LR1, self-hosted macOS runner. **Primary design:** this file. **Binding:**
  `CLAUDE.md` §§3.4, 4; `docs/ENGINEERING_STANDARDS.md`; ARC-154; the red-team record `_reviews/804-20261209.md`.
- **Implementation base:** `origin/main @ e40c664a` plus the design branch `docs/pr-design-ci-local-runner @ d36eea5a`
  (a fast-forward). Branch `ci/lr1-self-hosted-runner`, worktree `/Users/yuema137/mineworld-worktrees/impl-lr1-runner`.
- **Approved scope:** §1 and §9 (C-1 to C-4). **Frozen invariants:** I-LR-1 to I-LR-3, §0's four rulings, and
  everything stays hosted while `CI_RUNNER` is unset or `hosted`.
- **Endpoint authority, with sources:**
  - implementation, local validation and semantic commits: authorized (coordinator dispatch, 2026-12-09);
  - branch push and PR creation: authorized, never force-push and never push `main` (coordinator dispatch; CLAUDE.md
    §3.4 grant of 2026-11-27);
  - CI: one full run on the final head, because this PR changes CI (CLAUDE.md §3.4); never the `milestone` label;
  - **never** `sudo` or anything as root, never a repository-settings change (approval policy, `CI_RUNNER`), never
    a runner registration, never moving the live slot directory or replacing the live
    `cast-slots/with-slot.sh` (coordinator dispatch, from the freeze's execution rules). Every root step is in
    `scripts/ci_runner/install`, which the operator runs; the cut-over is `scripts/ci_runner/slot-cutover`,
    which the operator runs after merge;
  - merge: the coordinator's, after the operator's authorization. Not this session's.
- **Validation budget:** local, no root. Heavy local jobs through `cast-slots/with-slot.sh`; none was needed (the
  self-test is shell and Python, about a minute). **Post-merge synchronization owner:** the coordinator.
- **Stop condition:** PR open, full CI green on the exact final head, the install script reported to the
  coordinator.

### 13.2 Commit map

| Planned | Commit | Content |
| --- | --- | --- |
| C-2 | 1 | `scripts/ci_runner/with-slot.sh`, `slot-cutover`, `tests/with-slot.old.sh` (the live script before LR1, frozen as the mutant and the old-waiter fixture). First, because the kit's slot holder runs it. |
| C-1 | 2 | `scripts/ci_runner/` kit: `lib.sh`, `event-gate`, `job-started`, `job-completed`, `slot-holder`, `preflight`, `start-runner`, `health-check`, `install`, the two plist templates, `selftest.py` (which also carries C-2's self-test). |
| C-3 | 3 | `ci.yml` routing, the native cache key, the python-native toolchain step; `test_ci_execution.py` pins. |
| C-4 | 4 | ARC-387 and the ARC-154 note; this ledger. |

Checklist (implementation / validation / review, each with evidence):

- [x] C-2 implementation. [x] validation: `selftest.py` Slots (6) and Cutover (1) PASS. [x] review: §13.4 F-7, F-9.
- [x] C-1 implementation. [x] validation: `selftest.py` 23 tests PASS. [x] review: §13.4.
- [x] C-3 implementation. [x] validation: `test_ci_execution.py` 22 tests PASS. [x] review: every macOS
  `runs-on` read against the job list; Windows and Linux legs unchanged.
- [x] C-4 implementation. [x] validation: `check_decision_ids.py` PASS. [x] review: text against §2, §3.

### 13.3 Validation evidence (local, macOS 26.2 arm64, no root)

- `MWCI_SELFTEST_DIR=<worktree>/target/lr1-selftest python3 scripts/ci_runner/selftest.py`: **PASS**, 23 tests in
  54 s. Groups: Gate 3 (fork refusal from recorded events: same-repo, fork, deleted fork, absent `head.repo`, a
  non-string name, `pull_request_target`, `issue_comment`, no event; fail-closed on a missing jq, a failing jq, an
  unreadable, absent or unparsable event, an unset repository); Slots 6; Holder 2; Hooks 7; Preflight 4;
  Cutover 1.
- `uv run --locked python scripts/test_ci_execution.py`: **PASS**, 22 tests.
- `scripts/ci_runner/preflight --dry-run` on this Mac, as the operator: the expected misses (no install yet, so no
  `mwci`, no root-owned kit, no toolchain record); the inventory present here: Xcode CLT, git 2.50.1,
  git-lfs 3.7.1, uv 0.12.5. **INCONCLUSIVE** by design for the real inventory, which is the install's last step.
- `scripts/ci_runner/health-check --dry-run`: `CI_RUNNER is 'unset'`, nothing to check. **PASS** (read-only `gh`).
- **Not run here, by the freeze's rules:** anything as root (the install, the ACL, the LaunchDaemon), a registered
  runner, the cut-over on the live directory. A-LR-1, A-LR-2(a)(b)(c), A-LR-3's two-user and pre-group cases,
  A-LR-5, A-LR-6 and A-LR-7 are the operator's post-merge steps (§9).

**Mutants** (`scratchpad/mutants.py`; kit mutants on a scratch copy, workflow mutants on the file and restored):

| Id | Mutation | Caught by |
| --- | --- | --- |
| M1 | the previous `with-slot.sh` (`kill -0`, retry in place, unconditional trap, no loud failure) | Slots: EPERM, spin, trap, unusable directory |
| M2 | the gate allows any pull request | Gate |
| M3 | the gate passes a null `head.repo` | Gate |
| M4 | the hook reads the controls fail-open | Hooks, unreadable controls |
| M5 | `kill -0` liveness | Slots, EPERM |
| M6 | a failed reclaim retried in place | Slots, no spin (CPU) |
| M7 | job-completed kills the daemon's own tree | Hooks, strays |
| M8 | the holder never polls the Worker | Holder |
| M9 | the work-tree clean removes `target/` | Hooks |
| M10 | one macOS job without the fork condition | `test_ci_execution` |
| M11 | a Linux job on the Mac | `test_ci_execution` |
| M12 | the native cache key without the runner kind | `test_ci_execution` |
| M13 | local by default (`CI_RUNNER != 'hosted'`) | `test_ci_execution` |
| M14 | the disk floor lowered | Hooks, disk |
| M15 | preflight ignores a changed mode | Preflight |
| M16 | the persistence check skips the crontab | Hooks, persistence |
| M17 | `rustup toolchain install` on the local runner | `test_ci_execution` |

### 13.4 Findings and deviations

- **F-1 (bounded deviation, §2 "a pinned, root-owned `/usr/local/libexec/mineworld-ci/jq`").** A copy of Apple's
  `/usr/bin/jq` is killed by the kernel on execution (SIGKILL, exit 137; a platform `arm64e` binary outside the
  sealed system volume; observed here with `cp /usr/bin/jq …`, and `ditto` is refused). A copy would make the hook
  refuse every job. The hook uses `/usr/bin/jq` in place: root-owned, on the sealed system volume, unwritable by
  `mwci`. Preflight and install verify `codesign --verify -R='anchor apple'`, which survives OS updates and fails on
  any replacement. The red team's r3 note already proposed `/usr/bin/jq`.
- **F-2 (bounded correction, §3's ACL rights).** The listed rights lack `search`. Without it a process that holds
  only the named `user:` entry (C2's lane started before the group change) cannot enter the directory. The
  install grants `list,search,add_file,add_subdirectory,delete_child,readattr,writeattr,readextattr,writeextattr`
  plus both inherit flags, for `user:<operator>`, `user:mwci` and `group:mwslots`.
- **F-3 (bounded deviation, §2 "the job-started hook removes `_work/*/*` except `target/`").** When the hook runs,
  the runner has written this job's event file under `_work/_temp` (`GITHUB_EVENT_PATH`, which the gate reads) and
  downloaded its actions into `_work/_actions`. Removing those would break the job. The job-started hook removes
  every checkout's content except `target/`, and `_work/_tool` (where setup-uv puts its uv). The job-completed hook
  does the same and also removes `_work/_actions`. Both empty `CARGO_HOME/bin` (`/Users/mwci/.cargo/bin`, where
  taiki-e/install-action writes); the root-owned toolchains come first on the job's PATH. Residual, added to §2's:
  `_work/_actions` survives when job-completed never ran (a killed Worker). The pilot confirms the runner's
  order of "Set up job" and the hook.
- **F-4 (deviation from I-LR-2's mechanism wording; raised with the coordinator).** I-LR-2 says preflight re-reads
  the approval policy at every listener start. Preflight runs as `mwci`, and reading
  `actions/permissions/fork-pr-contributor-approval` needs an administrator's token, which I-LR-3 forbids `mwci`
  to hold. The same holds for §6's release-feed check (`gh` needs a login). I kept I-LR-3. The install refuses
  without the policy, as I-LR-2 requires, and `health-check`, the operator's LaunchAgent of §8 step 3, reads the
  policy every 30 min while `CI_RUNNER=local` and posts on #298 when it is not `all_external_contributors`. It
  also gives the two-week runner-version warning. The fork control itself, the hook, is unaffected.
- **F-5 (scope fact).** `platforms` has no macOS leg on `main` (`os: [windows-2025]`), so it needed no routing.
- **F-6 (hardening).** launchd opens a daemon's `StandardOutPath` as root, so a log in `_diag` would follow a
  symlink `mwci` planted there. The daemon logs to `/Library/Logs/mineworld-ci-runner.log`.
- **F-7 (with-slot, C-2).** A `sh` defers a TERM trap until its foreground child ends, so a slot holder could remove
  a slot late, after job-completed had freed it and a lane had taken it. The EXIT trap now removes the slot only
  while its `pid` is still the script's own. job-completed kills the holder with KILL and removes the slot itself.
  After a successful reclaim the same slot is retried at once; after a failed one the next slot is tried.
- **F-8 (toolchain, read-only).** `rustup toolchain install` writes into `RUSTUP_HOME`, which is root-owned. The
  python-native action skips it on a self-hosted runner and runs `rustc --version` instead. Consequence: a
  `rust-toolchain.toml` bump fails the local jobs until the operator re-runs the install, which installs the new
  channel. Recorded in ARC-387.
- **F-9 (cut-over order).** The new directory's `PAUSE` is created before the new `with-slot.sh` is installed (the
  design lists it after), so no job starts there before the operator removes it. The install also creates that
  `PAUSE`, so the runner, online after the install, holds any job until the cut-over. The drain removes the `pid`
  file of a slot whose holder is dead, so a killed job's slot becomes a filled tombstone. It ends only after two
  stable passes, which covers the instant between an old script's `mkdir` and its `pid` write.
- **F-10 (registration token).** The token lives in a shell variable and in `config.sh`'s argv for that one call,
  as in §6's `--token "$(cat)"`. It is never written to disk or exported.
- **F-11 (where the self-test runs).** The CI `fast` layer runs in the toolchain container, which has neither `ps`
  nor `jq`, so `selftest.py` is not wired into CI. It is run locally (the evidence above), and preflight checks
  the installed gate end to end at every daemon start. A change under `scripts/ci_runner/` selects the full run
  (`ci_impact.GLOBAL_PREFIXES` holds `scripts/ci_`).
- **F-12 (stray kill guard).** job-completed kills only when it runs as `mwci` itself (`id -un`). Run by anyone
  else, it would otherwise kill the wrong user's processes.
- **F-13 (install review, commit 5).** A self-review of the root script before publication found these, and
  each is fixed:
  - `sudo` may keep the operator's `HOME`, so the script sets `HOME=/var/root` and a fixed `PATH`;
  - `uv python install` writes `python3.12` shims into `~/.local/bin` unless told otherwise, so it gets
    `UV_PYTHON_BIN_DIR=$TOOLCHAINS/bin`;
  - `rustup` components are passed as `-c rustfmt -c clippy`;
  - a group member already present is not re-added;
  - preflight runs with `TMPDIR=/private/tmp`, because the operator's per-user temporary directory is closed to
    `mwci`.

  Run without root, the install refuses at once (`install: refused: run it with sudo`, exit 1). Both plist
  templates pass `plutil -lint`. The install itself is unexecuted until the operator runs it: **INCONCLUSIVE**
  until then.

### 13.5 Red-team review of #806 (`_reviews/806-20261209.md`, FAIL) and the repair (commit 6)

F-1 and F-4 were accepted.

- **B1, I-LR-1 bypass by a planted PATH entry.**
  - *Finding.* The jobs' PATH put `$CI_HOME/.cargo/bin`, which `mwci` can write, before `/usr/bin`. The hooks then
    found `dirname` (and `ps`, `find`, …) on that PATH, so one job could plant `dirname` and make every later hook
    source its own `lib.sh`.
  - *Fix.* Every kit script and `lib.sh` sets `PATH=/usr/bin:/bin:/usr/sbin:/sbin` and unsets `CDPATH ENV
    BASH_ENV` as its first statement. Preflight first saves the jobs' PATH for its inventory only. The libexec
    directory comes from `MWCI_LIBEXEC` (the root plist sets none; the default is fixed), never from `dirname`.
  - *with-slot.sh.* It keeps its caller's PATH for the command it runs, and calls `/bin/ls`, `/bin/mkdir`,
    `/bin/cat`, `/bin/ps`, `/bin/rm` and `/bin/sleep` by absolute path.
  - *The jobs' PATH* no longer holds `$CI_HOME/.cargo/bin`.
  - *Persistence.* `persistence_hits` requires CARGO_HOME's bin to be empty. job-started empties it before that
    check, and so do start-runner and job-completed.
  - *Tests.* New `PlantedPath` cases put 24 planted commands, `dirname` among them, first on PATH. A fork is still
    refused by `event-gate` and `job-started`. A same-repository job-started and job-completed, and `with-slot.sh`,
    run none of the planted commands. A static case requires the PATH line first in every kit script, and no
    `dirname` in any.
- **B2, root ran downloaded and operator-writable code.**
  - *Fix.* Root now executes nothing it downloaded and nothing the operator's account or an agent can write.
    Downloads run as the operator. rustup-init uses `curl --proto =https` from static.rust-lang.org; uv and
    cargo-nextest come as their GitHub release tarballs. Root copies each into the root-owned `$STAGE` and checks
    it there against the upstream-published SHA-256 pinned in `scripts/ci_runner/pins`.
  - *Pins:* rustup-init 1.29.0, uv 0.12.5, nextest 0.9.148. The install refuses when the pins differ from the
    workflow's uv and nextest pins.
  - *Unprivileged build.* With the daemon stopped and no `mwci` process alive, the toolchain directory is `mwci`'s.
    `mwci` runs rustup-init, `rustup toolchain install` and `uv python install`. Then the directory is
    `chown -R root:wheel`, and root copies in the two verified release binaries. Nothing is compiled.
  - *Sources of the pins:* the `.sha256` assets of `astral-sh/uv` 0.12.5 and `nextest-rs/nextest`
    cargo-nextest-0.9.148, read with `gh release download`; `static.rust-lang.org/rustup/archive/1.29.0/
    aarch64-apple-darwin/rustup-init.sha256`.
- **Recommendation adopted.** On approval drift, `health-check` also creates `/Users/Shared/mineworld-slots/PAUSE`,
  so new local jobs stop, not only alert. Stated limit: the LaunchAgent runs only while the operator is logged in to
  a GUI session.
- **N1.** The user and both groups get an explicit `GeneratedUID` (`uuidgen`). The install prints both members'
  `mwslots` membership and refuses unless `ls -le` shows `user:<operator>` and `user:mwci` resolved by name.
- **N2.** The registration and removal tokens reach `config.sh` on stdin, as `ACTIONS_RUNNER_INPUT_TOKEN`, and are
  never in an argv. Source: `actions/runner` `src/Runner.Listener/CommandSettings.cs` (prefix
  `ACTIONS_RUNNER_INPUT_`, `GetEnvArg`).
- **N3.** `--remove` deletes `/Library/Logs/mineworld-ci-runner.log` and says that `$SLOTS`, `mwslots` and the
  operator's health-check log stay.
- **Validation.**
  - `selftest.py`: 26 tests **PASS** (54 s).
  - Kit mutants: 16 of 16 caught. They are M1-M9 and M14-M16, as before, plus:
    - M18: job-started without its PATH line, with HERE from `dirname`;
    - M19: event-gate without its PATH line;
    - M20: `with-slot.sh` using `ps` from PATH;
    - M21: the persistence check ignoring CARGO_HOME's bin.
  - The install still refuses at once without root. `health-check --dry-run` **PASS**.

### 13.6 Re-review at 7d63b396 (PASS-WITH-NITS) and C1 (commit 7)

C1 (required before the install runs) is the window between the `mwci` build and the `chown` to root. A
surviving `mwci` process could plant a file that the chown launders into a root-owned one. The same window
exists for `$RUNNER_DIR` during `config.sh`.

- **`scripts/ci_runner/install-lib.sh` (new), sourced by the install.**
  - *`quiesce <user> <label> <plist>`.* It boots out the daemon and confirms it gone with
    `launchctl print system/<label>`, dying if it is still loaded. Then it loops until `pgrep -u` finds nothing:
    TERM for the first three tries, KILL after, dying after 15 tries. It refuses when `pgrep` cannot answer
    (exit other than 0 or 1, such as an unknown user).
  - *`owned_by_only <owner> <dir> [allowed…]`.* It dies on anything under `<dir>` that is not `<owner>`'s or
    carries a set-uid or set-gid bit, apart from pruned allowed leaves. A failing `find` also dies.
- **Where the install calls them.** It runs `quiesce` before each hand-over to `mwci` and again immediately
  before each `chown -R root:wheel`.
  - *The toolchains:* `owned_by_only root` after the chown.
  - *The runner directory:* the same, with `_work` and `_diag` allowed. Only after that check does root write
    `.path` and `.env`, first removing any planted file of those names.
  - Both directories get `chmod -R go-w,u-s,g-s`.
- **N1.** Every verified tarball (uv, nextest, the runner) is extracted with
  `tar --no-same-owner --no-same-permissions`, and the stage is stripped of set-id bits.
- **N2.** `with-slot.sh` now sets the system PATH first as well. It keeps the caller's PATH and restores it only
  for the command it runs, after the slot is held. The static PATH-first test covers it.
- **Tests.** A `Handover` group (4 cases) runs the functions as the sandbox user, whose live processes stand in
  for a surviving `mwci` process; pkill is a recorder that never kills.
  - A live process: refused after three TERMs and two KILLs.
  - `nobody`, which has no process, with no daemon: handed over.
  - A loaded daemon, or an unknown user: refused.
  - A file not root's, or a set-uid file: refused. An allowed leaf: passes.
- **Validation.**
  - `selftest.py`: 30 tests **PASS** (52 s).
  - Kit mutants: 21 of 22 caught. The new C1 mutants are all caught:
    - M22: the hand-over proceeds with a live process;
    - M23: no KILL escalation;
    - M24: no daemon check;
    - M25: set-uid ignored;
    - M26: an unknown user counted as no process;
    - M27: `with-slot.sh` without its PATH line.
  - **M20 now survives, as an equivalent mutant.** With the PATH line in `with-slot.sh`, a bare `ps` resolves to
    `/bin/ps`. The absolute paths are defence in depth, and M27 pins the line itself.

### 13.7 Last nit before the operator (C1 confirmed closed; commit 9)

The coordinator's own mutant (removing event-gate's head-equals-repo check) was caught by 4 self-tests. The
remaining nit: a `mwci` cron job or LaunchAgent could start a process while `mwci` owns the toolchain directory.
The second `quiesce` would kill it and carry on, and its file would become root-owned.

- **(a) `no_persistence <user> <home>`**, run as root before the first hand-over, and before the runner
  directory's.
  - It reads `crontab -l -u mwci`. Only the error "no crontab" counts as none; any other failure dies.
  - It dies on a non-empty `~mwci/Library/LaunchAgents`.
- **(b) `strict_handback <user> <label> <plist> <dir>`** replaces the second `quiesce`.
  - It runs after the build commands have exited, so any process of `mwci` found then is foreign.
  - On such a process, a loaded daemon, or an unanswerable `pgrep`, it kills the processes, removes the
    `mwci`-built directory, and dies. The directory is never kept.
  - It applies to the toolchains, and to the runner directory when `config.sh` ran in this install. In the second
    case the registration stays on GitHub, and the message says to remove it or run `--remove`. A re-install
    without a new registration never hands the runner directory to `mwci`, so the plain `quiesce` stays there.
- **Tests.**
  - `Handover` adds a crontab and LaunchAgent case: no crontab passes; a crontab line, an unreadable crontab and a
    LaunchAgent are refused.
  - It adds a strict-hand-back case: a live process, or a loaded daemon, refuses and removes the directory; with
    neither, the directory is kept.
- **Validation.**
  - `selftest.py`: 32 tests **PASS**.
  - Kit mutants: 24 of 25 caught. New and caught: M28 (`no_persistence` ignores the crontab), M29
    (`strict_handback` keeps the directory) and M30 (`strict_handback` kills and carries on).
  - M20 is equivalent, as recorded in §13.6.
