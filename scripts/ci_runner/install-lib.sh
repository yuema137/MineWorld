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
