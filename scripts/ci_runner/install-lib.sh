# Functions of scripts/ci_runner/install that guard a hand-over between mwci and root (C1 of the #806 review).
# Sourced by install, and by selftest.py. The QUIESCE_* overrides exist for the self-test only: install runs
# under sudo, which resets the environment, so none reaches it.
#
# The window: the toolchain directory (while rustup and uv build it) and the runner directory (while config.sh
# registers) belong to mwci, and are then chowned to root. A mwci process alive during the chown could plant a
# file that the chown would launder into a root-owned one, past preflight's persistence check.

QUIESCE_LAUNCHCTL="${QUIESCE_LAUNCHCTL:-/bin/launchctl}"
QUIESCE_PGREP="${QUIESCE_PGREP:-/usr/bin/pgrep}"
QUIESCE_PKILL="${QUIESCE_PKILL:-/usr/bin/pkill}"
QUIESCE_CRONTAB="${QUIESCE_CRONTAB:-/usr/bin/crontab}"
QUIESCE_SLEEP="${QUIESCE_SLEEP:-1}"
QUIESCE_TRIES="${QUIESCE_TRIES:-15}"

# quiesce <user> <daemon label> <daemon plist>: the daemon booted out and confirmed gone, then every process of
# <user> ended: TERM for the first three tries, KILL after. Dies when the daemon stays loaded or a process
# survives every try. Run immediately before each chown of a mwci-built directory to root.
quiesce() {
  "$QUIESCE_LAUNCHCTL" bootout system "$3" >/dev/null 2>&1 || true
  if "$QUIESCE_LAUNCHCTL" print "system/$2" >/dev/null 2>&1; then
    die "the daemon $2 is still loaded after bootout"
  fi
  tries=0
  while :; do
    # pgrep: 0 a match, 1 none; anything else (an unknown user, a failure) is no proof, so it refuses.
    found=0
    "$QUIESCE_PGREP" -u "$1" >/dev/null 2>&1 || found=$?
    [ "$found" = 1 ] && break
    [ "$found" = 0 ] || die "cannot tell whether $1 has processes (pgrep exit $found)"
    tries=$((tries + 1))
    if [ "$tries" -gt "$QUIESCE_TRIES" ]; then
      die "processes of $1 survive TERM and KILL: $("$QUIESCE_PGREP" -lu "$1" 2>/dev/null | head -n 5 | tr '\n' ' ')"
    fi
    if [ "$tries" -le 3 ]; then
      "$QUIESCE_PKILL" -TERM -u "$1" >/dev/null 2>&1 || true
    else
      "$QUIESCE_PKILL" -KILL -u "$1" >/dev/null 2>&1 || true
    fi
    sleep "$QUIESCE_SLEEP"
  done
}

# no_persistence <user> <home>: run as root before the first hand-over to <user>. Dies when <user> has a crontab
# or a LaunchAgent, either of which could start a process while <user> owns a directory root will take back.
no_persistence() {
  # "no crontab for <user>" is the one failure that means none; any other failure is no proof.
  if ! cron="$("$QUIESCE_CRONTAB" -l -u "$1" 2>&1)"; then
    case "$cron" in
      *"no crontab"*) cron="" ;;
      *) die "cannot read $1's crontab: $cron" ;;
    esac
  fi
  [ -z "$cron" ] || die "$1 has a crontab; remove it (crontab -r -u $1) before installing"
  agents="$2/Library/LaunchAgents"
  if [ -d "$agents" ] && [ -n "$(ls -A "$agents" 2>/dev/null)" ]; then
    die "$1 has LaunchAgents in $agents; remove them before installing"
  fi
}

# strict_handback <user> <label> <plist> <dir>: run after the build commands of <user> have exited. Any process of
# <user> still alive then was started by nothing this install ran, so the directory it may have written is
# discarded, never kept: the process is killed, <dir> removed, and the install dies.
strict_handback() {
  "$QUIESCE_LAUNCHCTL" bootout system "$3" >/dev/null 2>&1 || true
  if "$QUIESCE_LAUNCHCTL" print "system/$2" >/dev/null 2>&1; then
    rm -rf "$4"
    die "the daemon $2 is loaded after the build; $4 discarded"
  fi
  found=0
  "$QUIESCE_PGREP" -u "$1" >/dev/null 2>&1 || found=$?
  [ "$found" = 1 ] && return 0
  survivors="$("$QUIESCE_PGREP" -lu "$1" 2>/dev/null | head -n 5 | tr '\n' ' ')"
  "$QUIESCE_PKILL" -KILL -u "$1" >/dev/null 2>&1 || true
  rm -rf "$4"
  if [ "$found" = 0 ]; then
    die "a process of $1 outlived the build ($survivors); $4 discarded, run the install again"
  fi
  die "cannot tell whether $1 has processes (pgrep exit $found); $4 discarded"
}

# owned_by_only <owner> <dir> [allowed path...]: dies when anything under <dir>, apart from the allowed paths
# (pruned, with everything beneath them), is not owned by <owner>, or carries a set-uid or set-gid bit.
owned_by_only() {
  owner="$1"
  dir="$2"
  shift 2
  prune=""
  for allowed in "$@"; do prune="$prune -path $allowed -prune -o"; done
  # shellcheck disable=SC2086
  stray="$(find "$dir" $prune \( ! -user "$owner" -o -perm -4000 -o -perm -2000 \) -print 2>&1 | head -n 3)"
  [ -z "$stray" ] || die "not $owner's alone under $dir after the hand-over: $stray"
}
