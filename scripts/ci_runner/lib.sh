# Shared by the runner kit's hooks and preflight (LR1, .structured-coding/plans/ci-local-runner/
# pr-lr1-self-hosted-runner.md; docs/decisions/ARC-387.md). Sourced, never run.
#
# Every path has a production default. The MWCI_* overrides exist for the kit's self-test
# (scripts/ci_runner/selftest.py), which runs without root in a scratch directory. In production the
# hooks' environment comes from the root-owned LaunchDaemon plist, which sets none of them, and a job's
# `env:` never reaches a hook (the Worker runs the hook from its own environment before any step).

# B1 on #806: every kit script runs on a fixed system PATH. A job's PATH holds no directory mwci can write,
# and this repeats it for whoever sources the library.
PATH=/usr/bin:/bin:/usr/sbin:/sbin
export PATH
unset CDPATH ENV BASH_ENV

MWCI_LIBEXEC="${MWCI_LIBEXEC:-/usr/local/libexec/mineworld-ci}"
MWCI_USER="${MWCI_USER:-mwci}"
MWCI_HOME="${MWCI_HOME:-/Users/mwci}"
MWCI_RUNNER_DIR="${MWCI_RUNNER_DIR:-$MWCI_HOME/ci-runner/mac}"
MWCI_TOOLCHAINS="${MWCI_TOOLCHAINS:-$MWCI_HOME/.toolchains}"
MWCI_ROOT_OWNER="${MWCI_ROOT_OWNER:-root}"
# The event parser: Apple's jq on the sealed system volume, root-owned and Apple-signed. A copy of it
# elsewhere is killed by the kernel (a platform binary outside the system volume), so it is used in place
# and preflight verifies its Apple signature (PR design ledger, finding F-1).
MWCI_JQ="${MWCI_JQ:-/usr/bin/jq}"
MINEWORLD_SLOTS="${MINEWORLD_SLOTS:-/Users/Shared/mineworld-slots}"
# Seconds between the waits' log lines, and between the slot holder's polls of the Worker (§3).
MWCI_LOG_EVERY="${MWCI_LOG_EVERY:-60}"
MWCI_POLL="${MWCI_POLL:-10}"
# The gates of §3: prune below 55 GB free, fail below 50, wait while swap used exceeds 8 GiB.
MWCI_DISK_PRUNE_GB="${MWCI_DISK_PRUNE_GB:-55}"
MWCI_DISK_FLOOR_GB="${MWCI_DISK_FLOOR_GB:-50}"
MWCI_SWAP_LIMIT_MB="${MWCI_SWAP_LIMIT_MB:-8192}"

say() { echo "mineworld-ci: $*" >&2; }

# "<owner> <octal mode>" of a path, or nothing when it does not exist. Never follows a symlink.
owner_mode() {
  case "$(uname)" in
    Darwin) stat -f '%Su %Lp' "$1" 2>/dev/null ;;
    *) stat -c '%U %a' "$1" 2>/dev/null ;;
  esac
}

# Free space, in whole GB, on the volume holding $1 (MWCI_FAKE_DISK_GB in the self-test).
free_gb() {
  if [ -n "${MWCI_FAKE_DISK_GB:-}" ]; then echo "$MWCI_FAKE_DISK_GB"; return 0; fi
  df -Pk "$1" | awk 'NR == 2 { print int($4 * 1024 / 1000000000) }'
}

# Swap used, in whole MB, from `sysctl vm.swapusage` ("... used = 8396.25M ...").
swap_used_mb() {
  line="${MWCI_FAKE_SWAPUSAGE:-$(sysctl -n vm.swapusage 2>/dev/null)}"
  echo "$line" | sed -n 's/.*used = \([0-9][0-9]*\)[.0-9]*M.*/\1/p'
}

# The persistence routes of §2 that `mwci` itself could plant, checked as `mwci` by preflight at every
# daemon start and by the job-started hook before every job. Prints one line per hit; returns 1 on any.
persistence_hits() {
  hits=0
  cron="${MWCI_FAKE_CRONTAB-$(crontab -l 2>/dev/null)}"
  if [ -n "$cron" ]; then say "persistence: crontab of $(id -un) is not empty"; hits=1; fi
  agents="$MWCI_HOME/Library/LaunchAgents"
  if [ -d "$agents" ] && [ -n "$(ls -A "$agents" 2>/dev/null)" ]; then
    say "persistence: $agents is not empty"; hits=1
  fi
  for f in .zshrc .zprofile .zshenv .zlogin .bash_profile .bashrc .profile; do
    if [ -e "$MWCI_HOME/$f" ] || [ -L "$MWCI_HOME/$f" ]; then say "persistence: $MWCI_HOME/$f exists"; hits=1; fi
  done
  # CARGO_HOME's bin (taiki-e/install-action writes there during a job) is on no PATH, and must hold
  # nothing between jobs: job-completed and start-runner empty it.
  if [ -d "$MWCI_HOME/.cargo/bin" ] && [ -n "$(ls -A "$MWCI_HOME/.cargo/bin" 2>/dev/null)" ]; then
    say "persistence: $MWCI_HOME/.cargo/bin is not empty"; hits=1
  fi
  btm="$MWCI_HOME/Library/Application Support/com.apple.backgroundtaskmanagementagent"
  if [ -d "$btm" ] && [ -n "$(ls -A "$btm" 2>/dev/null)" ]; then
    say "persistence: login items registered in $btm"; hits=1
  fi
  # The toolchains a job executes must not be writable by mwci: owned by root (or the operator, for
  # Homebrew), and writable by neither group nor others.
  # A find that fails (an unknown user, an unreadable directory) is a hit: the check fails closed.
  # (None of these paths holds a space.)
  dirs="${MWCI_TOOL_DIRS:-$MWCI_LIBEXEC $MWCI_TOOLCHAINS /opt/homebrew/bin}"
  for dir in $dirs; do
    [ -e "$dir" ] || continue
    if ! found="$(find "$dir" \( -user "$MWCI_USER" -o -perm -0002 \) ! -type l -print 2>&1)"; then
      say "persistence: cannot inspect $dir: $(printf '%s' "$found" | head -n 1)"; hits=1; continue
    fi
    found="$(printf '%s' "$found" | head -n 1)"
    if [ -n "$found" ]; then say "persistence: $found is writable by or owned by $MWCI_USER"; hits=1; fi
  done
  return "$hits"
}

# The PID of the job's Runner.Worker: the nearest ancestor of this process whose program is named
# Runner.Worker. Prints nothing and returns 1 when there is none.
worker_pid() {
  pid=$$
  while [ -n "$pid" ] && [ "$pid" -gt 1 ]; do
    # shellcheck disable=SC2046
    set -- $(ps -o command= -p "$pid" 2>/dev/null)
    if [ "${1##*/}" = Runner.Worker ]; then echo "$pid"; return 0; fi
    pid="$(ps -o ppid= -p "$pid" 2>/dev/null | tr -d ' ')"
  done
  return 1
}

# Empties a runner work tree for the next job: every checkout under _work/<repo>/ loses everything but
# its target/ (§3: a warm target is the point of a local runner, and it is the named residue of §2),
# and the tool cache (_work/_tool) goes. With "all", the downloaded actions (_work/_actions) go too;
# the job-started hook never removes them, because the runner has already downloaded this job's actions
# and written its event file (_work/_temp) when the hook runs. CARGO_HOME's bin, where
# taiki-e/install-action puts a binary, is emptied: the root-owned toolchains come first on PATH.
clean_work() {
  work="$MWCI_RUNNER_DIR/_work"
  [ -d "$work" ] || return 0
  for checkout in "$work"/*/*; do
    [ -e "$checkout" ] || continue
    case "$checkout" in
      "$work"/_*) continue ;;
    esac
    if [ -d "$checkout" ] && [ ! -L "$checkout" ]; then
      for entry in "$checkout"/* "$checkout"/.[!.]* "$checkout"/..?*; do
        [ -e "$entry" ] || [ -L "$entry" ] || continue
        [ "$entry" = "$checkout/target" ] && [ -d "$entry" ] && [ ! -L "$entry" ] && continue
        rm -rf "$entry"
      done
    else
      rm -rf "$checkout"
    fi
  done
  rm -rf "$work/_tool"
  if [ "${1:-}" = all ]; then rm -rf "$work/_actions"; fi
  if [ -d "$MWCI_HOME/.cargo/bin" ]; then rm -rf "$MWCI_HOME/.cargo/bin"; fi
  return 0
}
